// SPDX-License-Identifier: MIT

//! Checked single-device commands using the same adaptor as the SDK bindings.

use std::{env, error::Error, ffi::OsString, path::PathBuf, sync::Arc, time::Duration};

use bigip_control::{
    Call, Class, ObjectRef, Problem, Value,
    blocking::{Adaptor, Device, Providers, Run},
    credential::Password,
    driver::rest::RestDriver,
    transport::{
        Connection,
        https::{CaCertificates, Options},
    },
};
use serde_json::{Value as Json, json};

use crate::read_object;

#[derive(Clone, Copy)]
pub enum Journal {
    Memory,
    Required,
}

pub fn with_adaptor(
    journal: Journal,
    action: impl FnOnce(&Adaptor, &str, &Call) -> Result<Json, Box<dyn Error>>,
) -> Result<Json, Box<dyn Error>> {
    let host = env::var("BIGIP_HOST")?;
    let account = env::var("BIGIP_USERNAME")?;
    let options = Options {
        verify_tls: true,
        ca: env::var_os("BIGIP_CA_FILE")
            .map(CaCertificates::from_file)
            .transpose()?,
        ..Options::default()
    };
    let connection = Connection::https(&host, &account, &options)?;
    let providers = match journal {
        Journal::Memory => Providers::in_memory(),
        Journal::Required => {
            let path = env::var_os("BIGIP_JOURNAL")
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
                .ok_or("set BIGIP_JOURNAL to the durable journal directory")?;
            Providers::journal(path)?
        }
    };
    let providers = providers.credentials(Arc::new(|_: &Call, _: &str, _: &str| {
        env::var("BIGIP_PASSWORD").map(Password::from).map_err(|_| {
            Problem::new(
                Class::MissingInput,
                "f5ctl.credentials.password",
                "BIGIP_PASSWORD is not set",
            )
        })
    }));
    let adaptor = Adaptor::open([(host.as_str(), RestDriver::new(connection))], providers)?;
    let call = Call::within(Duration::from_secs(60)).forbid_irreversible();
    action(&adaptor, &host, &call)
}

pub fn read_live(kind: &str, name: &str, links: &[OsString]) -> Result<Json, Box<dyn Error>> {
    with_adaptor(Journal::Memory, |adaptor, host, call| {
        read_object(&adaptor.device(host)?, call, kind, name, links)
    })
}

pub fn plan_pool_description(
    device: &Device,
    call: &Call,
    request_id: &str,
    name: &str,
    description: &str,
) -> Result<Json, Box<dyn Error>> {
    let key = ObjectRef::new("ltm/pool", name);
    let mut transaction = device.transaction(Some(request_id));
    transaction.set(&key, &["description"], Value::Text(description.into()));
    transaction.load(call)?;
    Ok(transaction.stored())
}

pub fn apply(device: &Device, call: &Call, stored: &Json) -> Result<Json, Box<dyn Error>> {
    let mut transaction = device.restore(stored)?;
    let run = match transaction.find_run()? {
        Some(run) => run,
        None => transaction.submit(call)?,
    };
    outcome(&run, call)
}

pub fn outcome(run: &Run, call: &Call) -> Result<Json, Box<dyn Error>> {
    let outcome = run
        .outcome(call)
        .map_err(|error| format!("run {}: {error}", run.id()))?;
    let state = if outcome.is_committed() {
        "committed"
    } else {
        "satisfied"
    };
    Ok(json!({"run_id": run.id(), "state": state, "attempt": outcome.attempt()}))
}

pub fn status(run: &Run) -> Result<Json, Box<dyn Error>> {
    let status = run.status()?;
    Ok(json!({
        "run_id": status.id,
        "state": status.state,
        "attempts": status.attempts,
        "cause": status
            .cause
            .map(|cause| bigip_control::record::record(&cause.into())),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bigip_transport_fixture::Device as Fixture;

    #[test]
    fn a_checked_change_reuses_the_original_run() {
        let fixture = Fixture::with_pool("/Common/checkout", &[]).verified();
        let adaptor = Adaptor::open(
            [(
                "fixture",
                RestDriver::new(Connection::fixture(fixture.clone())),
            )],
            Providers::in_memory(),
        )
        .unwrap();
        let device = adaptor.device("fixture").unwrap();
        let call = Call::new();
        let plan =
            plan_pool_description(&device, &call, "checkout-1", "/Common/checkout", "approved")
                .unwrap();
        assert_eq!(fixture.state().commits, 0);

        let first = apply(&device, &call, &plan).unwrap();
        assert_eq!(first["state"], "committed");
        let run = adaptor.run_for_request("checkout-1").unwrap();
        assert_eq!(status(&run).unwrap()["run_id"], first["run_id"]);
        assert_eq!(apply(&device, &call, &plan).unwrap(), first);
        assert_eq!(fixture.state().commits, 1);
    }
}
