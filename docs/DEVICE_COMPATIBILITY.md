# Device compatibility policy

Inventory identity uses UUID plus manufacturer, family, exact model, hardware revision, generation, firmware, board ID, serial when available, management addresses, MACs, interfaces, role, capabilities, transports, compatibility status and last verified time. IP and informal names are never primary identity. A family adapter may share parsing, but model/revision/firmware behavior is gated by evidence.

| Level | Claim and evidence |
| --- | --- |
| L0 Discovered | scoped observation only |
| L1 Identified | model/revision/firmware evidence recorded |
| L2 Monitored | specific metrics verified |
| L3 Managed and Readable | authenticated read/backup verified |
| L4 Provisionable | operation-specific apply and rollback verified in controlled lab |
| L5 Hardware Certified | documented physical model + revision + firmware + operation test matrix |

Candidates: MikroTik RouterOS 7 routers, switches, wireless and CHR; RouterOS 6 future. Ubiquiti PowerBeam, LiteBeam, NanoStation/Loco, NanoBeam, Rocket/Prism across airMAX M and AC generations and verified airOS 5/6/8 combinations. TP-Link Pharos, Omada AP/switch/gateway, standalone AP/home router/managed switch. D-Link managed switch, supported AP/router. Generic ICMP/SNMP/LLDP and manually represented unmanaged/unknown devices. **All are targets, none currently supported or certified.**

Roles: PtP transmitter/receiver, PtMP AP/station, transparent bridge, repeater, HotSpot AP, PPPoE client, DHCP router, home router, VLAN access/trunk/distribution switch, core router, management device and custom role. Each role declares required capability predicates. UI only offers predicates satisfied by verified device evidence; unknown means blocked. Provisioning profiles are immutable versions bound to exact model/revision and tested firmware ranges. Wireless settings obey regulatory domain and vendor restrictions.

Certification records need hardware IDs, firmware build, transport, operation, lab topology, before/after exports, test date, operator, failures and recovery proof. CHR or mocked responses do not certify physical hardware. See [test plan](TEST_PLAN.md).
