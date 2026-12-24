#!/usr/bin/env bash
# Show what each BIG-IP of an estate has, and what it does not use.
#
# The script reads an estate definition. It reads the devices and archives that
# the definition names, and it changes nothing on them. Without an argument, it
# uses the saved configuration in this repository and needs no device.
#
#     examples/read-an-estate.sh [ESTATE]
#
# For live devices, set F5_PASSWORD first, or let each command ask for it.
set -euo pipefail

estate=${1:-$(dirname "$0")/shops.estate}

# Use the command from the PATH. F5_QUERY can name a different one.
f5=${F5_QUERY:-f5-query}

# Count the objects of every device. The command shows each device with its name.
# If one device does not answer, the command shows a warning for it and
# continues with the others.
echo "== Objects of each device"
"$f5" stats "estate:$estate"

# Read the virtual servers of every device with one query. The first column is
# the name of the device, because the answer has the rows of all devices.
echo "== Virtual servers"
"$f5" query '.ltm.virtual[] | tsv(source_file(.), ."full-path", .destination)' "estate:$estate"

# Find the objects that nothing uses. The command prints tmsh commands that
# delete them, as text. It does not send them to the device. Read them before
# you use them.
echo "== Objects without a use"
"$f5" cleanup "estate:$estate"

# Read one device. The text after the # is the name of the device in the
# definition.
echo "== What refers to one pool of lb-saved"
"$f5" grep /Shop/green "estate:$estate#lb-saved"
