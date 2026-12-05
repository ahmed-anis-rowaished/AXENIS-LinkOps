# Network profile design

Profiles are versioned, user-defined policy/configuration objects containing management scopes, discovery allowlists, VLANs, sites, interfaces, device roles, polling limits and transport authorizations. Validate CIDR, overlapping scopes, VLAN 1–4094, gateway/pool membership and explicit routing context. A changed profile yields a diff and requires operator confirmation before scanning; no profile applies router changes automatically.

## Example: AK Net — ISP Network Profile

**Unverified reference only.** Core identity ISP-CORE; MikroTik RB1100AHx4 Dude Edition, RouterOS reference 7.23.8; lab CHR on VirtualBox. ether1 WAN; ether2 tagged distribution trunk; ether3 untagged management access; bridge br-isp. Management VLAN 99, subnet 10.99.0.0/24, gateway 10.99.0.1, DHCP pool 10.99.0.100–10.99.0.199. Subscriber VLANs 101–160; HotSpot default 101–150; PPPoE default 151–160. Local User Manager/RADIUS with reference RADIUS address 127.0.0.1.

SSH and WinBox are restricted to the management network in the reference. RouterOS API and API-SSL are disabled by default. SSH is the initial candidate transport; API, REST, SNMP and Layer 2 discovery need explicit authorization/configuration. No management service is enabled automatically, WAN exposure is forbidden, and subscriber isolation remains intact. These values are profile data, never business logic constants.

No live network was inspected. Importing this example must remain a simulation until the operator checks actual scope and authorization.
