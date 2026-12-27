mod guidance;
mod publication;
mod traffic;

use std::{
    error::Error,
    future::{Future, ready},
};

use rmcp::{
    ErrorData, RoleServer, ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{
        CacheScope, CallToolResult, Implementation, ListResourcesResult, ListToolsResult,
        PaginatedRequestParams, ProtocolVersion, ReadResourceRequestParams, ReadResourceResponse,
        ReadResourceResult, Resource, ResourceContents, ServerCapabilities, ServerConfig,
    },
    service::RequestContext,
    tool, tool_handler, tool_router,
    transport::{async_rw::AsyncRwTransport, stdio},
};

use crate::{
    guidance::GuideQuery,
    traffic::{TrafficMap, TrafficQuery},
};

const SCOPE_URI: &str = "bigip://catalogue/mcp";
const SCOPE: &str = include_str!("scope.md");
const MAX_REQUEST_BYTES: usize = 64 * 1024;
const CACHE_TTL_MS: u64 = 60_000;

struct Server {
    map: TrafficMap,
    tool_router: ToolRouter<Self>,
}

impl Server {
    fn new() -> Self {
        Self {
            map: TrafficMap::new(),
            tool_router: Self::tool_router(),
        }
    }
}

#[tool_router]
impl Server {
    /// Look up a profile type, iRule event or representative flow chain. For a named
    /// factory profile or scoped published observation, report the available evidence.
    /// The result distinguishes checked facts from public source references.
    #[tool(annotations(
        read_only_hint = true,
        destructive_hint = false,
        open_world_hint = false
    ))]
    fn traffic_map(
        &self,
        Parameters(query): Parameters<TrafficQuery>,
    ) -> Result<CallToolResult, ErrorData> {
        self.map
            .lookup(&query)
            .map(CallToolResult::structured)
            .map_err(|message| ErrorData::invalid_params(message, None))
    }

    /// Find the responsible SDK layer, relevant calls, and native-reference entry points for a task.
    #[tool(annotations(
        read_only_hint = true,
        destructive_hint = false,
        open_world_hint = false
    ))]
    fn sdk_guide(Parameters(query): Parameters<GuideQuery>) -> CallToolResult {
        CallToolResult::structured(guidance::guide(&query))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .build(),
        )
        .with_server_info(Implementation::new("f5-mcp", env!("CARGO_PKG_VERSION")))
        .with_instructions("Read-only BIG-IP traffic-map facts and SDK navigation. Use tool evidence to distinguish registry facts from device observations.")
    }

    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListToolsResult, ErrorData>> {
        let result = ListToolsResult::with_all_items(self.tool_router.list_all());
        ready(Ok(if uses_cache_hints(&context) {
            result
                .with_ttl_ms(CACHE_TTL_MS)
                .with_cache_scope(CacheScope::Public)
        } else {
            result
        }))
    }

    fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListResourcesResult, ErrorData>> {
        let result = ListResourcesResult::with_all_items(vec![
            Resource::new(SCOPE_URI, "BIG-IP MCP scope").with_mime_type("text/markdown"),
        ]);
        ready(Ok(if uses_cache_hints(&context) {
            result
                .with_ttl_ms(CACHE_TTL_MS)
                .with_cache_scope(CacheScope::Public)
        } else {
            result
        }))
    }

    fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ReadResourceResponse, ErrorData>> {
        if request.uri != SCOPE_URI {
            return ready(Err(ErrorData::resource_not_found(
                "Unknown MCP resource.",
                None,
            )));
        }
        let result = ReadResourceResult::new(vec![
            ResourceContents::text(
                format!("{SCOPE}\n{}", publication::scope_links()),
                request.uri,
            )
            .with_mime_type("text/markdown"),
        ]);
        let result = if uses_cache_hints(&context) {
            result
                .with_ttl_ms(CACHE_TTL_MS)
                .with_cache_scope(CacheScope::Public)
        } else {
            result
        };
        ready(Ok(result.into()))
    }
}

fn uses_cache_hints(context: &RequestContext<RoleServer>) -> bool {
    context
        .protocol_version()
        .is_some_and(|version| version >= ProtocolVersion::V_2026_07_28)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    if let Some(argument) = std::env::args_os().nth(1) {
        if argument == "--version" || argument == "-V" {
            println!("f5-mcp {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        return Err("Usage: f5-mcp [--version]".into());
    }
    let (input, output) = stdio();
    let transport = AsyncRwTransport::<RoleServer, _, _>::new(input, output)
        .with_max_line_length(MAX_REQUEST_BYTES);
    Server::new().serve(transport).await?.waiting().await?;
    Ok(())
}
