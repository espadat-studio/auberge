# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.26.6](https://github.com/espadat-studio/auberge/compare/v0.26.5...v0.26.6) - 2026-12-30

### Apps

- *(forgejo)* bump to 17.0.5 ([#1373](https://github.com/espadat-studio/auberge/pull/1373))
- *(colporteur)* bump to 0.6.16 ([#1372](https://github.com/espadat-studio/auberge/pull/1372))
- *(deps)* bump postcss-selector-parser from 7.1.7 to 7.2.1 in /docs in the npm_and_yarn group across 1 directory ([#1371](https://github.com/espadat-studio/auberge/pull/1371))
- *(deps)* bump parse5 from 7.3.0 to 8.1.1 in /docs in the npm_and_yarn group across 1 directory ([#1370](https://github.com/espadat-studio/auberge/pull/1370))
- *(forgejo)* bump to 17.0.4 ([#1368](https://github.com/espadat-studio/auberge/pull/1368))
- *(uv)* bump to 0.13.15 ([#1369](https://github.com/espadat-studio/auberge/pull/1369))
- *(deps)* bump semver from 7.8.5 to 7.8.6 in /docs in the npm_and_yarn group across 1 directory ([#1364](https://github.com/espadat-studio/auberge/pull/1364))

### Fixed

- *(ansible)* give each app its own jre directory ([#1374](https://github.com/espadat-studio/auberge/pull/1374))
- *(paperless)* sync admin password on every deploy ([#1367](https://github.com/espadat-studio/auberge/pull/1367))
- *(memsearch)* cap tokenizers below 1.0 ([#1366](https://github.com/espadat-studio/auberge/pull/1366))

## [0.26.5](https://github.com/espadat-studio/auberge/compare/v0.26.4...v0.26.5) - 2026-12-17

### Apps

- *(memsearch)* bump to 0.4.30 ([#1359](https://github.com/espadat-studio/auberge/pull/1359))
- *(forgejo)* bump to 17.0.3 ([#1358](https://github.com/espadat-studio/auberge/pull/1358))
- *(deps)* bump vite from 8.3.5 to 8.4.4 in /docs in the npm_and_yarn group across 1 directory ([#1360](https://github.com/espadat-studio/auberge/pull/1360))
- *(stirling)* bump to 25.0.5.1+2 ([#1361](https://github.com/espadat-studio/auberge/pull/1361))
- *(uv)* bump to 0.13.14 ([#1362](https://github.com/espadat-studio/auberge/pull/1362))

## [0.26.4](https://github.com/espadat-studio/auberge/compare/v0.26.3...v0.26.4) - 2026-12-10

### Apps

- *(colporteur)* bump to 0.6.15 ([#1357](https://github.com/espadat-studio/auberge/pull/1357))
- *(baikal)* bump to 0.13.1 ([#1356](https://github.com/espadat-studio/auberge/pull/1356))
- *(memsearch)* bump to 0.4.27 ([#1354](https://github.com/espadat-studio/auberge/pull/1354))
- *(colporteur)* bump to 0.6.14 ([#1353](https://github.com/espadat-studio/auberge/pull/1353))

## [0.26.3](https://github.com/espadat-studio/auberge/compare/v0.26.2...v0.26.3) - 2026-12-04

### Apps

- *(headscale)* bump to 0.29.8 ([#1350](https://github.com/espadat-studio/auberge/pull/1350))

### Fixed

- *(headscale)* pin the 0.29.8 release checksum ([#1352](https://github.com/espadat-studio/auberge/pull/1352))
- *(bichon-expunge)* read each IMAP password once per run ([#1348](https://github.com/espadat-studio/auberge/pull/1348))

## [0.26.2](https://github.com/espadat-studio/auberge/compare/v0.26.1...v0.26.2) - 2026-12-01

### Fixed

- *(bichon-expunge)* read the archive journal through sudo ([#1346](https://github.com/espadat-studio/auberge/pull/1346))
- *(backup)* wait out an in-flight timer run before quiescing its server ([#1345](https://github.com/espadat-studio/auberge/pull/1345))

## [0.26.1](https://github.com/espadat-studio/auberge/compare/v0.26.0...v0.26.1) - 2026-11-30

### Apps

- *(agent_users)* bump to 2026.11.15 ([#1341](https://github.com/espadat-studio/auberge/pull/1341))
- *(forgejo)* bump to 17.0.2 ([#1342](https://github.com/espadat-studio/auberge/pull/1342))
- *(colporteur)* bump to 0.6.13 ([#1339](https://github.com/espadat-studio/auberge/pull/1339))
- *(agent_users)* bump to 2026.11.14 ([#1338](https://github.com/espadat-studio/auberge/pull/1338))

## [0.26.0](https://github.com/espadat-studio/auberge/compare/v0.25.1...v0.26.0) - 2026-11-23

### Added

- *(hermes)* [**breaking**] grant read/write access to the knowledge vault ([#1335](https://github.com/espadat-studio/auberge/pull/1335))

### Apps

- *(tailscale)* bump to 1.104.7 ([#1336](https://github.com/espadat-studio/auberge/pull/1336))

## [0.25.1](https://github.com/espadat-studio/auberge/compare/v0.25.0...v0.25.1) - 2026-11-23

### Added

- *(hermes)* pass an intervals.icu api key into the gateway env ([#1331](https://github.com/espadat-studio/auberge/pull/1331))

### Apps

- *(colporteur)* bump to 0.6.12 ([#1333](https://github.com/espadat-studio/auberge/pull/1333))
- *(agent_users)* bump to 2026.11.12 ([#1332](https://github.com/espadat-studio/auberge/pull/1332))
- *(caddy)* bump to v0.1.3 ([#1330](https://github.com/espadat-studio/auberge/pull/1330))
- *(agent_users)* bump to 2026.11.8 ([#1329](https://github.com/espadat-studio/auberge/pull/1329))

## [0.25.0](https://github.com/espadat-studio/auberge/compare/v0.24.0...v0.25.0) - 2026-11-14

### Added

- *(config)* resolve only the ! values a run reads ([#1324](https://github.com/espadat-studio/auberge/pull/1324))

### Changed

- *(zone)* resolve only the zone tokens a run reads ([#1326](https://github.com/espadat-studio/auberge/pull/1326))
- *(config)* run each ! command once per process ([#1321](https://github.com/espadat-studio/auberge/pull/1321))

## [0.24.0](https://github.com/espadat-studio/auberge/compare/v0.23.0...v0.24.0) - 2026-11-12

### Added

- *(bichon)* bound expunge coverage by the internal store count ([#1315](https://github.com/espadat-studio/auberge/pull/1315))

### Fixed

- *(bichon)* match header-less messages by body hash, not by count ([#1320](https://github.com/espadat-studio/auberge/pull/1320))
- *(deploy)* show the whole ansible failure and its task ([#1318](https://github.com/espadat-studio/auberge/pull/1318))
- *(bichon)* judge expunge identity coverage across the account ([#1314](https://github.com/espadat-studio/auberge/pull/1314))

## [0.23.0](https://github.com/espadat-studio/auberge/compare/v0.22.4...v0.23.0) - 2026-11-12

### Added

- *(bichon)* show live progress during bichon rescan ([#1306](https://github.com/espadat-studio/auberge/pull/1306))

### Fixed

- *(tailscale)* hold the client at its pinned version ([#1303](https://github.com/espadat-studio/auberge/pull/1303))

## [0.22.4](https://github.com/espadat-studio/auberge/compare/v0.22.3...v0.22.4) - 2026-11-12

### Apps

- *(colporteur)* bump to 0.6.11 ([#1300](https://github.com/espadat-studio/auberge/pull/1300))
- *(agent_users)* bump to 2026.11.6 ([#1299](https://github.com/espadat-studio/auberge/pull/1299))
- *(aoe)* bump to 1.22.3 ([#1297](https://github.com/espadat-studio/auberge/pull/1297))
- *(agent_users)* bump to 2026.11.4 ([#1296](https://github.com/espadat-studio/auberge/pull/1296))

### Fixed

- *(bichon)* let the operator read the email archive ([#1302](https://github.com/espadat-studio/auberge/pull/1302))

## [0.22.3](https://github.com/espadat-studio/auberge/compare/v0.22.2...v0.22.3) - 2026-11-06

### Fixed

- *(bichon)* confirm the search index rebuild non-interactively ([#1294](https://github.com/espadat-studio/auberge/pull/1294))

## [0.22.2](https://github.com/espadat-studio/auberge/compare/v0.22.1...v0.22.2) - 2026-11-06

### Fixed

- *(bichon)* rebuild the search index on deploy when a release needs it ([#1292](https://github.com/espadat-studio/auberge/pull/1292))

## [0.22.1](https://github.com/espadat-studio/auberge/compare/v0.22.0...v0.22.1) - 2026-11-06

### Apps

- *(aoe)* bump to 1.22.0 ([#1289](https://github.com/espadat-studio/auberge/pull/1289))
- *(immich)* bump to 3.3.6 ([#1282](https://github.com/espadat-studio/auberge/pull/1282))
- *(agent_users)* bump to 2026.11.1 ([#1281](https://github.com/espadat-studio/auberge/pull/1281))
- *(stirling)* bump to 3.3.0 ([#1285](https://github.com/espadat-studio/auberge/pull/1285))
- *(opencode)* bump to 2.2.3 ([#1278](https://github.com/espadat-studio/auberge/pull/1278))
- *(paperless)* bump to 3.4.1 ([#1284](https://github.com/espadat-studio/auberge/pull/1284))
- *(paperless)* bump to 3.4.0 ([#1277](https://github.com/espadat-studio/auberge/pull/1277))
- *(agent_users)* bump to 2026.11.0 ([#1276](https://github.com/espadat-studio/auberge/pull/1276))
- *(opencode)* bump to 2.2.2 ([#1274](https://github.com/espadat-studio/auberge/pull/1274))
- *(tailscale)* bump to 1.104.5 ([#1268](https://github.com/espadat-studio/auberge/pull/1268))
- *(opencode)* bump to 2.2.1 ([#1270](https://github.com/espadat-studio/auberge/pull/1270))

## [0.22.0](https://github.com/espadat-studio/auberge/compare/v0.21.6...v0.22.0) - 2026-11-02

### Added

- *(baikal)* [**breaking**] give the DAV user its own password ([#1264](https://github.com/espadat-studio/auberge/pull/1264))

### Other

- *(deps)* update jdx/mise-action digest to f5be966 ([#1266](https://github.com/espadat-studio/auberge/pull/1266))
- *(deps)* update taiki-e/install-action digest to 97888a1 ([#1265](https://github.com/espadat-studio/auberge/pull/1265))
- *(docs)* update dependency astro to v7.4.5 ([#1263](https://github.com/espadat-studio/auberge/pull/1263))
- *(deps)* update release-plz/action digest to 66b324f ([#1262](https://github.com/espadat-studio/auberge/pull/1262))
- *(colporteur)* bump to 0.6.10 ([#1260](https://github.com/espadat-studio/auberge/pull/1260))

## [0.21.6](https://github.com/espadat-studio/auberge/compare/v0.21.5...v0.21.6) - 2026-11-02

### Fixed

- *(headscale)* mark cli verified against 0.29.7 ([#1257](https://github.com/espadat-studio/auberge/pull/1257))
- *(standby)* give jobs a loopback address of their own ([#1244](https://github.com/espadat-studio/auberge/pull/1244))

### Other

- *(actual)* bump to 26.11.0 ([#1259](https://github.com/espadat-studio/auberge/pull/1259))
- *(deps)* update taiki-e/install-action digest to 3b728f3 ([#1258](https://github.com/espadat-studio/auberge/pull/1258))
- *(opencode)* bump to 2.2.0 ([#1256](https://github.com/espadat-studio/auberge/pull/1256))
- *(uv)* bump to 0.13.6 ([#1253](https://github.com/espadat-studio/auberge/pull/1253))
- *(bichon)* bump to 2.3.0 ([#1254](https://github.com/espadat-studio/auberge/pull/1254))
- *(deps)* update jdx/hk to 2.11.0 ([#1255](https://github.com/espadat-studio/auberge/pull/1255))
- *(deps)* update taiki-e/install-action digest to 040ce91 ([#1249](https://github.com/espadat-studio/auberge/pull/1249))
- *(agent_users)* bump to 2026.10.25 ([#1251](https://github.com/espadat-studio/auberge/pull/1251))
- *(deps)* update jdx/mise-action digest to 6612f0e ([#1250](https://github.com/espadat-studio/auberge/pull/1250))
- *(headscale)* bump to 0.29.7 ([#1246](https://github.com/espadat-studio/auberge/pull/1246))
- *(agent_users)* bump to 2026.10.24 ([#1245](https://github.com/espadat-studio/auberge/pull/1245))
- *(docs)* update dependency @astrojs/starlight to v0.42.8 ([#1247](https://github.com/espadat-studio/auberge/pull/1247))

## [0.21.5](https://github.com/espadat-studio/auberge/compare/v0.21.4...v0.21.5) - 2026-10-30

### Fixed

- *(deps)* bump rustls to 0.23.46 ([#1243](https://github.com/espadat-studio/auberge/pull/1243))
- *(config)* fail on unresolved ! commands and show their stderr ([#1240](https://github.com/espadat-studio/auberge/pull/1240))

### Other

- *(agent_users)* bump to 2026.10.23 ([#1242](https://github.com/espadat-studio/auberge/pull/1242))
- *(deps)* update jdx/mise-action digest to 6be3c7e ([#1227](https://github.com/espadat-studio/auberge/pull/1227))
- *(agent_users)* bump to 2026.10.21 ([#1229](https://github.com/espadat-studio/auberge/pull/1229))
- *(deps)* update jdx/hk to 2.10.0 ([#1241](https://github.com/espadat-studio/auberge/pull/1241))
- *(docs)* update dependency astro to v7.4.4 ([#1235](https://github.com/espadat-studio/auberge/pull/1235))
- *(deps)* update taiki-e/install-action digest to d042af6 ([#1234](https://github.com/espadat-studio/auberge/pull/1234))
- *(blocky)* bump to 5.6.0 ([#1236](https://github.com/espadat-studio/auberge/pull/1236))

## [0.21.4](https://github.com/espadat-studio/auberge/compare/v0.21.3...v0.21.4) - 2026-10-28

### Other

- *(tailscale)* bump to 1.104.4 ([#1232](https://github.com/espadat-studio/auberge/pull/1232))
- *(opencode)* bump to 1.19.4 ([#1230](https://github.com/espadat-studio/auberge/pull/1230))
- *(deps)* update dependency node to v26 ([#1233](https://github.com/espadat-studio/auberge/pull/1233))
- *(paperless)* bump to 3.3.4 ([#1231](https://github.com/espadat-studio/auberge/pull/1231))
- *(deps)* update release-plz/action digest to f67a7e7 ([#1228](https://github.com/espadat-studio/auberge/pull/1228))
- *(uv)* bump to 0.13.5 ([#1225](https://github.com/espadat-studio/auberge/pull/1225))
- *(deps)* update jdx/hk to 2.9.0 ([#1226](https://github.com/espadat-studio/auberge/pull/1226))
- *(agent_users)* bump to 2026.10.20 ([#1221](https://github.com/espadat-studio/auberge/pull/1221))
- *(forgejo)* bump to 17.0.1 ([#1222](https://github.com/espadat-studio/auberge/pull/1222))
- *(memsearch)* bump to 0.4.23 ([#1223](https://github.com/espadat-studio/auberge/pull/1223))
- *(deps)* update taiki-e/install-action digest to 42b98ff ([#1220](https://github.com/espadat-studio/auberge/pull/1220))

## [0.21.3](https://github.com/espadat-studio/auberge/compare/v0.21.2...v0.21.3) - 2026-10-26

### Added

- *(tailscale)* pin the client as a Tool Version ([#1217](https://github.com/espadat-studio/auberge/pull/1217))

### Fixed

- *(versions)* paginate github-releases so grimmory resolves upstream ([#1219](https://github.com/espadat-studio/auberge/pull/1219))
- *(headscale)* cap the unit's memory at 256M ([#1215](https://github.com/espadat-studio/auberge/pull/1215))

## [0.21.2](https://github.com/espadat-studio/auberge/compare/v0.21.1...v0.21.2) - 2026-10-26

### Fixed

- *(baikal)* classify the release directories #1176 exposed ([#1212](https://github.com/espadat-studio/auberge/pull/1212))
- turn master green after #1167 and #1182 ([#1210](https://github.com/espadat-studio/auberge/pull/1210))

## [0.21.1](https://github.com/espadat-studio/auberge/compare/v0.21.0...v0.21.1) - 2026-10-26

### Fixed

- *(ansible)* count IPv6 addresses in the ingress gate ([#1209](https://github.com/espadat-studio/auberge/pull/1209))
- *(hermes)* probe the install with --version ([#1208](https://github.com/espadat-studio/auberge/pull/1208))
- *(standby)* let the per-job reset start the runner ([#1207](https://github.com/espadat-studio/auberge/pull/1207))
- *(ssh)* add a standalone playbook to re-apply the ssh role ([#1206](https://github.com/espadat-studio/auberge/pull/1206))
- *(ansible)* keep role guards on a tag shared across the roster ([#1205](https://github.com/espadat-studio/auberge/pull/1205))
- *(deploy)* sort the app menu and draw checkboxes in ascii ([#1202](https://github.com/espadat-studio/auberge/pull/1202))

### Other

- *(deps)* bump undici from 8.10.2 to 8.12.3 in /docs in the npm_and_yarn group across 1 directory ([#1174](https://github.com/espadat-studio/auberge/pull/1174))
- *(uv)* bump to 0.13.4 ([#1198](https://github.com/espadat-studio/auberge/pull/1198))

## [0.21.0](https://github.com/espadat-studio/auberge/compare/v0.20.4...v0.21.0) - 2026-10-25

### Fixed

- *(hermes)* run the gateway as its own unprivileged user ([#1197](https://github.com/espadat-studio/auberge/pull/1197))
- *(ansible)* bind every release download to a co-pinned digest ([#1195](https://github.com/espadat-studio/auberge/pull/1195))
- *(ansible)* install actual unprivileged, keep colporteur on loopback ([#1194](https://github.com/espadat-studio/auberge/pull/1194))
- *(host)* revoke the tailnet node and flag stale records on host removal ([#1193](https://github.com/espadat-studio/auberge/pull/1193))
- *(standby)* reset the runner's state before every job ([#1192](https://github.com/espadat-studio/auberge/pull/1192))
- *(forgejo)* declare the outbound fetch policy and cap repo creation ([#1191](https://github.com/espadat-studio/auberge/pull/1191))
- *(paperless)* serve redis on a group-only socket ([#1190](https://github.com/espadat-studio/auberge/pull/1190))
- *(backup)* stage dumps privately and restore them least-privileged ([#1189](https://github.com/espadat-studio/auberge/pull/1189))
- *(caddy)* read zone tokens from a root-only env file ([#1188](https://github.com/espadat-studio/auberge/pull/1188))
- *(ssh)* let hardening win over sshd_config.d drop-ins ([#1187](https://github.com/espadat-studio/auberge/pull/1187))
- *(bichon)* bind archive dedup to body content ([#1184](https://github.com/espadat-studio/auberge/pull/1184))
- *(syncthing)* require gui login and deny the runner loopback ([#1183](https://github.com/espadat-studio/auberge/pull/1183))
- *(headscale)* validate minted pre-auth keys and pass extra vars as JSON ([#1181](https://github.com/espadat-studio/auberge/pull/1181))
- *(ansible)* stop recursive file tasks from following symlinks ([#1176](https://github.com/espadat-studio/auberge/pull/1176))
- *(agent)* keep root off paths the agent user controls ([#1179](https://github.com/espadat-studio/auberge/pull/1179))
- *(blocky)* keep the zone token and root-run binaries out of blocky's reach ([#1180](https://github.com/espadat-studio/auberge/pull/1180))
- *(ansible)* stage root downloads in a root-private directory ([#1177](https://github.com/espadat-studio/auberge/pull/1177))

### Other

- *(build-grimmory)* build upstream code without a write token ([#1186](https://github.com/espadat-studio/auberge/pull/1186))
- *(renovate-checksums)* trust only renovate and base-ref code ([#1185](https://github.com/espadat-studio/auberge/pull/1185))
- *(examples)* vouch for immich snapshot times from a local ledger ([#1182](https://github.com/espadat-studio/auberge/pull/1182))
- *(uv)* bump to 0.13.3 ([#1175](https://github.com/espadat-studio/auberge/pull/1175))

## [0.20.4](https://github.com/espadat-studio/auberge/compare/v0.20.3...v0.20.4) - 2026-10-24

### Fixed

- *(caddy)* serve the admin API on a private unix socket and drop debug ([#1170](https://github.com/espadat-studio/auberge/pull/1170))

### Other

- *(agent_users)* bump to 2026.10.19 ([#1169](https://github.com/espadat-studio/auberge/pull/1169))
- *(deps)* update jdx/mise-action digest to 82a612c ([#1166](https://github.com/espadat-studio/auberge/pull/1166))
- *(deps)* update release-plz/action digest to b2baf30 ([#1168](https://github.com/espadat-studio/auberge/pull/1168))
- *(deps)* update taiki-e/install-action digest to eaa248e ([#1165](https://github.com/espadat-studio/auberge/pull/1165))
- *(headscale)* bump to 0.29.6 ([#1167](https://github.com/espadat-studio/auberge/pull/1167))
- *(paperless)* bump to 3.3.3 ([#1171](https://github.com/espadat-studio/auberge/pull/1171))
- *(stirling)* bump to 3.2.2 ([#1172](https://github.com/espadat-studio/auberge/pull/1172))
- *(standby)* bump to 2.338.1 ([#1153](https://github.com/espadat-studio/auberge/pull/1153))
- *(deps)* update jdx/hk to 2.8.1 ([#1163](https://github.com/espadat-studio/auberge/pull/1163))
- *(docs)* update dependency @astrojs/starlight to v0.42.7 ([#1164](https://github.com/espadat-studio/auberge/pull/1164))
- *(deps)* update release-plz/action digest to 7ef5e4d ([#1159](https://github.com/espadat-studio/auberge/pull/1159))
- *(agent_users)* bump to 2026.10.18 ([#1162](https://github.com/espadat-studio/auberge/pull/1162))
- *(memsearch)* bump to 0.4.22 ([#1160](https://github.com/espadat-studio/auberge/pull/1160))

## [0.20.3](https://github.com/espadat-studio/auberge/compare/v0.20.2...v0.20.3) - 2026-10-22

### Fixed

- *(standby)* install libicu so the runner can start ([#1155](https://github.com/espadat-studio/auberge/pull/1155))

### Other

- *(standby)* list Checks read among the flip App's permissions ([#1157](https://github.com/espadat-studio/auberge/pull/1157))

## [0.20.2](https://github.com/espadat-studio/auberge/compare/v0.20.1...v0.20.2) - 2026-10-22

### Added

- *(ci)* add the standby runner role and billing-flip poller ([#1152](https://github.com/espadat-studio/auberge/pull/1152))
- *(syncthing)* add device-id and pair for agent hosts ([#1151](https://github.com/espadat-studio/auberge/pull/1151))
- *(grimmory)* refuse a pin with no built release ([#1146](https://github.com/espadat-studio/auberge/pull/1146))

### Fixed

- *(cli)* prompt for required args that clap rejects ([#1150](https://github.com/espadat-studio/auberge/pull/1150))

### Other

- *(agent_users)* bump to 2026.10.17 ([#1147](https://github.com/espadat-studio/auberge/pull/1147))
- *(agents)* run the agent tier as an unprivileged user ([#1145](https://github.com/espadat-studio/auberge/pull/1145))
- *(deps)* update dependency java-jdk to v25.0.5+8.0.lts ([#1143](https://github.com/espadat-studio/auberge/pull/1143))
- *(deps)* update github/codeql-action digest to 9b32540 ([#1131](https://github.com/espadat-studio/auberge/pull/1131))
- *(adr)* scope the standby runner group to the nine private repos
- *(adr)* amend the standby runner record
- *(stirling)* bump to 25.0.5+8 ([#1138](https://github.com/espadat-studio/auberge/pull/1138))
- *(docs)* override postcss-selector-parser to 7.1.6+ ([#1139](https://github.com/espadat-studio/auberge/pull/1139))
- *(adr)* record the standby runner for exhausted hosted minutes
- *(stirling)* bump to 3.2.1 ([#1136](https://github.com/espadat-studio/auberge/pull/1136))
- *(aoe)* bump to 1.21.0 ([#1135](https://github.com/espadat-studio/auberge/pull/1135))
- *(deps)* update taiki-e/install-action digest to 19c7190 ([#1134](https://github.com/espadat-studio/auberge/pull/1134))
- *(freshrss)* bump to 1.30.4 ([#1129](https://github.com/espadat-studio/auberge/pull/1129))
- *(deps)* update rust-lang/crates-io-auth-action action to v1.0.6 ([#1133](https://github.com/espadat-studio/auberge/pull/1133))
- *(immich)* bump to 3.3.5 ([#1132](https://github.com/espadat-studio/auberge/pull/1132))
- *(docs)* update dependency astro to v7.4.2 ([#1130](https://github.com/espadat-studio/auberge/pull/1130))

## [0.20.1](https://github.com/espadat-studio/auberge/compare/v0.20.0...v0.20.1) - 2026-10-21

### Fixed

- *(freshrss)* serve from php-fpm so php upgrades reach the running app ([#1127](https://github.com/espadat-studio/auberge/pull/1127))

## [0.20.0](https://github.com/espadat-studio/auberge/compare/v0.19.16...v0.20.0) - 2026-10-21

### Added

- *(forgejo)* serve git over ssh on the tailnet only ([#1121](https://github.com/espadat-studio/auberge/pull/1121))

### Fixed

- *(dns)* publish the host's public address, not its route ([#1125](https://github.com/espadat-studio/auberge/pull/1125))

### Other

- *(opencode)* bump to 1.19.3 ([#1122](https://github.com/espadat-studio/auberge/pull/1122))
- *(deps)* update release-plz/action digest to 8b5bf23 ([#1119](https://github.com/espadat-studio/auberge/pull/1119))
- *(deps)* update jdx/mise-action digest to 8418fed ([#1118](https://github.com/espadat-studio/auberge/pull/1118))

## [0.19.16](https://github.com/espadat-studio/auberge/compare/v0.19.15...v0.19.16) - 2026-10-21

### Other

- *(paperless)* bump to 3.3.2 ([#1117](https://github.com/espadat-studio/auberge/pull/1117))
- *(bichon)* bump to 2.2.0 ([#1114](https://github.com/espadat-studio/auberge/pull/1114))
- *(deps)* update jdx/hk to 2.8.0 ([#1116](https://github.com/espadat-studio/auberge/pull/1116))
- *(opencode)* bump to 1.19.2 ([#1115](https://github.com/espadat-studio/auberge/pull/1115))
- *(immich)* bump to 3.3.4 ([#1113](https://github.com/espadat-studio/auberge/pull/1113))
- *(baikal)* bump to 0.13.0 ([#1109](https://github.com/espadat-studio/auberge/pull/1109))
- *(deps)* update jdx/hk to 2.7.1 ([#1105](https://github.com/espadat-studio/auberge/pull/1105))
- *(docs)* update dependency astro to v7.4.1 ([#1108](https://github.com/espadat-studio/auberge/pull/1108))
- *(deps)* update jdx/mise-action digest to fc42bcc ([#1104](https://github.com/espadat-studio/auberge/pull/1104))
- *(deps)* update release-plz/action digest to 6caa8d3 ([#1106](https://github.com/espadat-studio/auberge/pull/1106))

## [0.19.15](https://github.com/espadat-studio/auberge/compare/v0.19.14...v0.19.15) - 2026-10-20

### Fixed

- *(caddy)* start without the tailnet IP to break boot deadlock ([#1103](https://github.com/espadat-studio/auberge/pull/1103))
- *(build)* bump eyre to 0.6.14 to clear semicolon-in-macro warnings ([#1099](https://github.com/espadat-studio/auberge/pull/1099))

### Other

- *(uv)* bump to 0.13.1 ([#1102](https://github.com/espadat-studio/auberge/pull/1102))
- *(paperless)* bump to 3.3.1 ([#1100](https://github.com/espadat-studio/auberge/pull/1100))

## [0.19.14](https://github.com/espadat-studio/auberge/compare/v0.19.13...v0.19.14) - 2026-10-17

### Added

- *(stirling)* add a tailnet-only Stirling-PDF playbook ([#1095](https://github.com/espadat-studio/auberge/pull/1095))

### Other

- *(stirling)* list stirling-pdf in readme, index, intro and config keys
- *(colporteur)* bump to 0.6.9 ([#1096](https://github.com/espadat-studio/auberge/pull/1096))
- *(deps)* update taiki-e/install-action digest to 9252097 ([#1093](https://github.com/espadat-studio/auberge/pull/1093))
- *(deps)* update jdx/mise-action digest to 9b200bc ([#1091](https://github.com/espadat-studio/auberge/pull/1091))
- *(deps)* update jdx/hk to 2.7.0 ([#1092](https://github.com/espadat-studio/auberge/pull/1092))

## [0.19.13](https://github.com/espadat-studio/auberge/compare/v0.19.12...v0.19.13) - 2026-10-16

### Other

- *(forgejo)* bump to 17.0.0 ([#1087](https://github.com/espadat-studio/auberge/pull/1087))
- *(deps)* update dtolnay/rust-toolchain digest to b725eda ([#1088](https://github.com/espadat-studio/auberge/pull/1088))
- *(opencode)* bump to 1.19.0 ([#1089](https://github.com/espadat-studio/auberge/pull/1089))
- *(deps)* update actions/setup-java digest to b843ebf ([#1083](https://github.com/espadat-studio/auberge/pull/1083))
- *(uv)* bump to 0.13.0 ([#1082](https://github.com/espadat-studio/auberge/pull/1082))
- *(immich)* bump to 3.3.3 ([#1080](https://github.com/espadat-studio/auberge/pull/1080))

## [0.19.12](https://github.com/espadat-studio/auberge/compare/v0.19.11...v0.19.12) - 2026-10-14

### Added

- *(tailscale)* advertise auberge as an exit node ([#1079](https://github.com/espadat-studio/auberge/pull/1079))

### Fixed

- *(ansible)* resolve a relative playbook path before ansible runs ([#1078](https://github.com/espadat-studio/auberge/pull/1078))

### Other

- *(headscale)* bump to 0.29.5 ([#1075](https://github.com/espadat-studio/auberge/pull/1075))
- *(uv)* bump to 0.12.24 ([#1076](https://github.com/espadat-studio/auberge/pull/1076))

## [0.19.11](https://github.com/espadat-studio/auberge/compare/v0.19.10...v0.19.11) - 2026-10-13

### Other

- *(deps)* update actions/create-github-app-token digest to 64ab729 ([#1070](https://github.com/espadat-studio/auberge/pull/1070))
- *(deps)* update release-plz/action digest to 8921286 ([#1071](https://github.com/espadat-studio/auberge/pull/1071))
- *(colporteur)* bump to 0.6.8 ([#1072](https://github.com/espadat-studio/auberge/pull/1072))

## [0.19.10](https://github.com/espadat-studio/auberge/compare/v0.19.9...v0.19.10) - 2026-10-12

### Other

- *(forgejo)* bump to 16.0.6 ([#1069](https://github.com/espadat-studio/auberge/pull/1069))
- *(deps)* update jdx/hk to 2.6.0 ([#1068](https://github.com/espadat-studio/auberge/pull/1068))
- *(deps)* update jdx/mise-action digest to 08ae2a0 ([#1067](https://github.com/espadat-studio/auberge/pull/1067))
- *(deps)* update taiki-e/install-action digest to 2eb6de2 ([#1066](https://github.com/espadat-studio/auberge/pull/1066))
- *(opencode)* bump to 1.18.35 ([#1065](https://github.com/espadat-studio/auberge/pull/1065))
- *(paperless)* bump to 3.3.0 ([#1064](https://github.com/espadat-studio/auberge/pull/1064))
- *(deps)* update release-plz/action digest to f393a7b ([#1063](https://github.com/espadat-studio/auberge/pull/1063))
- *(deps)* update taiki-e/install-action digest to b1351b8 ([#1062](https://github.com/espadat-studio/auberge/pull/1062))
- pass client-id to create-github-app-token ([#1061](https://github.com/espadat-studio/auberge/pull/1061))
- *(immich)* bump to 3.3.1 ([#1057](https://github.com/espadat-studio/auberge/pull/1057))
- *(deps)* update dtolnay/rust-toolchain digest to 686976e ([#1058](https://github.com/espadat-studio/auberge/pull/1058))

## [0.19.9](https://github.com/espadat-studio/auberge/compare/v0.19.8...v0.19.9) - 2026-10-08

### Added

- *(config)* set and remove per-host overrides from the CLI ([#1056](https://github.com/espadat-studio/auberge/pull/1056))

### Fixed

- *(ssh)* offer only the host's key on every cli connection ([#1055](https://github.com/espadat-studio/auberge/pull/1055))

### Other

- *(docs)* update dependency @astrojs/starlight to v0.42.6 ([#1051](https://github.com/espadat-studio/auberge/pull/1051))
- *(aoe)* bump to 1.19.0 ([#1052](https://github.com/espadat-studio/auberge/pull/1052))
- *(docs)* update dependency astro to v7.3.8 ([#1050](https://github.com/espadat-studio/auberge/pull/1050))
- *(uv)* bump to 0.12.23 ([#1049](https://github.com/espadat-studio/auberge/pull/1049))
- *(deps)* update github/codeql-action digest to 24c5418 ([#1048](https://github.com/espadat-studio/auberge/pull/1048))

## [0.19.8](https://github.com/espadat-studio/auberge/compare/v0.19.7...v0.19.8) - 2026-10-08

### Other

- *(immich)* bump to 3.3.0 ([#1044](https://github.com/espadat-studio/auberge/pull/1044))
- *(deps)* update release-plz/action digest to 18641b6 ([#1043](https://github.com/espadat-studio/auberge/pull/1043))
- *(docs)* update dependency astro to v7.3.7 ([#1045](https://github.com/espadat-studio/auberge/pull/1045))
- *(bichon)* bump to 2.1.1 ([#1042](https://github.com/espadat-studio/auberge/pull/1042))
- *(uv)* bump to 0.12.22 ([#1039](https://github.com/espadat-studio/auberge/pull/1039))
- *(deps)* bump the npm_and_yarn group across 1 directory with 2 updates ([#1038](https://github.com/espadat-studio/auberge/pull/1038))
- *(deps)* bump http-cache-semantics from 4.2.0 to 4.3.0 in /docs in the npm_and_yarn group across 1 directory ([#1034](https://github.com/espadat-studio/auberge/pull/1034))
- *(docs)* update dependency astro to v7.3.6 ([#1037](https://github.com/espadat-studio/auberge/pull/1037))
- *(deps)* update taiki-e/install-action digest to bb0282c ([#1036](https://github.com/espadat-studio/auberge/pull/1036))
- *(deps)* bump the cargo group across 1 directory with 2 updates ([#1035](https://github.com/espadat-studio/auberge/pull/1035))

## [0.19.7](https://github.com/espadat-studio/auberge/compare/v0.19.6...v0.19.7) - 2026-10-06

### Other

- *(examples)* register an admin page passed whole as given ([#1029](https://github.com/espadat-studio/auberge/pull/1029))
- *(examples)* seed the content repo and add the editor on onboarding ([#1032](https://github.com/espadat-studio/auberge/pull/1032))
- *(examples)* ask for the onboarding token when run by hand ([#1030](https://github.com/espadat-studio/auberge/pull/1030))
- *(opencode)* bump to 1.18.34 ([#1028](https://github.com/espadat-studio/auberge/pull/1028))
- *(freshrss)* bump to 1.30.1 ([#1027](https://github.com/espadat-studio/auberge/pull/1027))

## [0.19.6](https://github.com/espadat-studio/auberge/compare/v0.19.5...v0.19.6) - 2026-10-05

### Fixed

- *(paperless)* rebuild the search index on every release change ([#1026](https://github.com/espadat-studio/auberge/pull/1026))

### Other

- *(deps)* update taiki-e/install-action digest to db63522 ([#1024](https://github.com/espadat-studio/auberge/pull/1024))
- *(colporteur)* bump to 0.6.7 ([#1023](https://github.com/espadat-studio/auberge/pull/1023))

## [0.19.5](https://github.com/espadat-studio/auberge/compare/v0.19.4...v0.19.5) - 2026-10-05

### Other

- *(deps)* update jdx/hk to 2.5.0 ([#1020](https://github.com/espadat-studio/auberge/pull/1020))
- *(deps)* update jdx/mise-action digest to 2d8d4ca ([#1019](https://github.com/espadat-studio/auberge/pull/1019))
- *(uv)* bump to 0.12.21 ([#1021](https://github.com/espadat-studio/auberge/pull/1021))
- *(uv)* bump to 0.12.20 ([#1017](https://github.com/espadat-studio/auberge/pull/1017))
- *(bichon)* bump to 2.1.0 ([#1015](https://github.com/espadat-studio/auberge/pull/1015))
- *(opencode)* bump to 1.18.33 ([#1014](https://github.com/espadat-studio/auberge/pull/1014))
- *(deps)* update jdx/mise-action digest to 94c60b3 ([#1018](https://github.com/espadat-studio/auberge/pull/1018))
- *(deps)* update taiki-e/install-action digest to c6be25d ([#1016](https://github.com/espadat-studio/auberge/pull/1016))
- *(actual)* bump to 26.10.0 ([#1013](https://github.com/espadat-studio/auberge/pull/1013))
- *(deps)* update dtolnay/rust-toolchain digest to 89b1218 ([#1012](https://github.com/espadat-studio/auberge/pull/1012))
- *(deps)* bump devalue from 5.9.2 to 5.9.4 in /docs in the npm_and_yarn group across 1 directory ([#1010](https://github.com/espadat-studio/auberge/pull/1010))
- *(aoe)* bump to 1.18.0 ([#1011](https://github.com/espadat-studio/auberge/pull/1011))
- *(docs)* update dependency @astrojs/starlight to v0.42.5 ([#1009](https://github.com/espadat-studio/auberge/pull/1009))
- *(deps)* update jdx/mise-action digest to 7a4e45a ([#1008](https://github.com/espadat-studio/auberge/pull/1008))
- *(deps)* update taiki-e/install-action digest to badb8c3 ([#1005](https://github.com/espadat-studio/auberge/pull/1005))
- *(hermes)* bump to v2026.9.24 ([#1004](https://github.com/espadat-studio/auberge/pull/1004))
- *(uv)* bump to 0.12.19 ([#1006](https://github.com/espadat-studio/auberge/pull/1006))

## [0.19.4](https://github.com/espadat-studio/auberge/compare/v0.19.3...v0.19.4) - 2026-09-29

### Other

- *(immich)* bump to 3.2.4 ([#1002](https://github.com/espadat-studio/auberge/pull/1002))
- *(deps)* update jdx/mise-action action to v5 ([#1003](https://github.com/espadat-studio/auberge/pull/1003))
- *(uv)* bump to 0.12.18 ([#1001](https://github.com/espadat-studio/auberge/pull/1001))
- *(deps)* update jdx/hk to 2.4.0 ([#999](https://github.com/espadat-studio/auberge/pull/999))
- *(opencode)* bump to 1.18.32 ([#1000](https://github.com/espadat-studio/auberge/pull/1000))
- *(hermes)* bump to v2026.9.21 ([#998](https://github.com/espadat-studio/auberge/pull/998))
- *(deps)* update taiki-e/install-action digest to 23d41aa ([#997](https://github.com/espadat-studio/auberge/pull/997))
- *(paperless)* bump to 3.2.1 ([#995](https://github.com/espadat-studio/auberge/pull/995))

## [0.19.3](https://github.com/espadat-studio/auberge/compare/v0.19.2...v0.19.3) - 2026-09-25

### Other

- *(deps)* update jdx/hk to 2.2.0 ([#994](https://github.com/espadat-studio/auberge/pull/994))
- *(docs)* bump the docs theme to v0.4.0
- *(paperless)* bump to 3.2.0 ([#992](https://github.com/espadat-studio/auberge/pull/992))
- *(aoe)* bump to 1.17.2 ([#991](https://github.com/espadat-studio/auberge/pull/991))
- *(docs)* update dependency astro to v7.3.5 ([#990](https://github.com/espadat-studio/auberge/pull/990))
- *(docs)* update dependency @astrojs/starlight to v0.42.4 ([#989](https://github.com/espadat-studio/auberge/pull/989))

## [0.19.2](https://github.com/espadat-studio/auberge/compare/v0.19.1...v0.19.2) - 2026-09-25

### Other

- *(navidrome)* bump to 0.64.2 ([#987](https://github.com/espadat-studio/auberge/pull/987))
- *(memsearch)* bump to 0.4.21 ([#986](https://github.com/espadat-studio/auberge/pull/986))
- *(deps)* update github/codeql-action digest to 2892aa5 ([#984](https://github.com/espadat-studio/auberge/pull/984))
- *(deps)* update taiki-e/install-action digest to 45fceba ([#985](https://github.com/espadat-studio/auberge/pull/985))
- bump local node version

## [0.19.1](https://github.com/espadat-studio/auberge/compare/v0.19.0...v0.19.1) - 2026-09-23

### Fixed

- *(caddy)* remove the fqdn-named vhost an app-named one replaces ([#979](https://github.com/espadat-studio/auberge/pull/979))
- *(zone)* resolve zone pair refs before handing them to ansible ([#975](https://github.com/espadat-studio/auberge/pull/975))

### Other

- *(zone)* stop registering one operator's zone name in the key registry ([#983](https://github.com/espadat-studio/auberge/pull/983))
- *(dns)* pin XDG_CONFIG_HOME in the discover_subdomains tests ([#982](https://github.com/espadat-studio/auberge/pull/982))
- *(headscale)* bump to 0.29.4 and verify its cli contract ([#976](https://github.com/espadat-studio/auberge/pull/976))
- *(uv)* bump to 0.12.17 ([#977](https://github.com/espadat-studio/auberge/pull/977))

## [0.19.0](https://github.com/espadat-studio/auberge/compare/v0.18.0...v0.19.0) - 2026-09-23

### Added

- *(caddy)* every vhost states its own acme token ([#964](https://github.com/espadat-studio/auberge/pull/964))
- *(ansible)* pass each app's zone down as computed vars ([#959](https://github.com/espadat-studio/auberge/pull/959))
- *(config)* resolve an app's zone from a named pair of keys ([#957](https://github.com/espadat-studio/auberge/pull/957))

### Fixed

- *(dns)* name auberge deploy in the off-zone refusal ([#974](https://github.com/espadat-studio/auberge/pull/974))
- *(caddy)* name a vhost file after its app, not its fqdn ([#965](https://github.com/espadat-studio/auberge/pull/965))
- *(preflight)* demand a guarded role's zone off its serving gate ([#962](https://github.com/espadat-studio/auberge/pull/962))
- *(dns)* name the off-zone apps a run cannot reach ([#958](https://github.com/espadat-studio/auberge/pull/958))

### Other

- *(deps)* update jdx/hk to 2.1.0 ([#972](https://github.com/espadat-studio/auberge/pull/972))
- *(blocky)* bump to 5.5.2 ([#971](https://github.com/espadat-studio/auberge/pull/971))
- *(deps)* update taiki-e/install-action digest to 4765db2 ([#970](https://github.com/espadat-studio/auberge/pull/970))
- *(deps)* update taiki-e/install-action digest to cae505d ([#966](https://github.com/espadat-studio/auberge/pull/966))
- *(docs)* update dependency @astrojs/starlight to v0.42.3 ([#967](https://github.com/espadat-studio/auberge/pull/967))
- *(uv)* bump to 0.12.16 ([#968](https://github.com/espadat-studio/auberge/pull/968))
- *(docs)* update dependency astro to v7.3.4 ([#969](https://github.com/espadat-studio/auberge/pull/969))
- *(agents)* record the out-of-scope convention
- *(ansible)* re-spell domain_key as zone ([#963](https://github.com/espadat-studio/auberge/pull/963))
- *(ansible)* roles compose their fqdn off their app's zone ([#961](https://github.com/espadat-studio/auberge/pull/961))
- *(deps)* repoint @espadat/docs-theme after history rewrite
- *(adr)* record the zone model and its rollout
- *(navidrome)* bump to 0.64.1 ([#947](https://github.com/espadat-studio/auberge/pull/947))

## [0.18.0](https://github.com/espadat-studio/auberge/compare/v0.17.15...v0.18.0) - 2026-09-21

### Added

- *(forgejo)* self-hosted git forge as a systemd service ([#939](https://github.com/espadat-studio/auberge/pull/939))
- *(dns)* resolve migrate's target address from the inventory ([#932](https://github.com/espadat-studio/auberge/pull/932))

### Fixed

- *(forgejo)* serve cors headers so decap can exchange its login code ([#946](https://github.com/espadat-studio/auberge/pull/946))
- *(bichon)* verify-coverage picks its host, account and folder ([#935](https://github.com/espadat-studio/auberge/pull/935))
- *(bichon)* reconcile-folders picks its host and account like rescan ([#931](https://github.com/espadat-studio/auberge/pull/931))
- *(host)* prompt for the host when rename's old name is omitted ([#930](https://github.com/espadat-studio/auberge/pull/930))
- *(backup)* prompt for the host when verify's -H is omitted ([#928](https://github.com/espadat-studio/auberge/pull/928))
- *(cli)* name the candidates when a picker cannot be drawn ([#927](https://github.com/espadat-studio/auberge/pull/927))

### Other

- *(forgejo)* onboard a content repo instead of mirroring to github ([#944](https://github.com/espadat-studio/auberge/pull/944))
- *(examples)* reconcile decap redirect URIs on re-run
- *(examples)* onboard a github repo onto forgejo for decap
- *(colporteur)* bump to 0.6.6 ([#940](https://github.com/espadat-studio/auberge/pull/940))
- *(forgejo)* correct the decap oauth fields against upstream source ([#941](https://github.com/espadat-studio/auberge/pull/941))
- *(cli)* fence that a selector argument is resolved by a picker ([#938](https://github.com/espadat-studio/auberge/pull/938))
- *(bichon)* one way to reach a host's Bichon and its accounts ([#937](https://github.com/espadat-studio/auberge/pull/937))

## [0.17.15](https://github.com/espadat-studio/auberge/compare/v0.17.14...v0.17.15) - 2026-09-20

### Other

- *(uv)* bump to 0.12.15 ([#921](https://github.com/espadat-studio/auberge/pull/921))
- *(deps)* update taiki-e/install-action digest to e88e69e ([#920](https://github.com/espadat-studio/auberge/pull/920))
- *(opencode)* bump to 1.18.31 ([#918](https://github.com/espadat-studio/auberge/pull/918))
- *(uv)* bump to 0.12.14 ([#919](https://github.com/espadat-studio/auberge/pull/919))
- *(hermes)* bump to v2026.9.14 ([#917](https://github.com/espadat-studio/auberge/pull/917))
- *(deps)* update release-plz/action digest to b8d6b54 ([#916](https://github.com/espadat-studio/auberge/pull/916))
- *(docs)* update dependency @astrojs/starlight to v0.42.2 ([#915](https://github.com/espadat-studio/auberge/pull/915))
- *(deps)* update taiki-e/install-action digest to 8dd8cde ([#914](https://github.com/espadat-studio/auberge/pull/914))
- *(deps)* update github/codeql-action digest to 1c5b675 ([#913](https://github.com/espadat-studio/auberge/pull/913))
- *(aoe)* bump to 1.16.1 ([#908](https://github.com/espadat-studio/auberge/pull/908))
- *(blocky)* bump to 5.5.1 ([#909](https://github.com/espadat-studio/auberge/pull/909))
- *(deps)* update taiki-e/install-action digest to 9874fc3 ([#907](https://github.com/espadat-studio/auberge/pull/907))
- *(deps)* update release-plz/action digest to d6c5627 ([#906](https://github.com/espadat-studio/auberge/pull/906))
- *(docs)* update dependency @espadat/docs-theme to v0.3.0 ([#905](https://github.com/espadat-studio/auberge/pull/905))
- *(docs)* update dependency astro to v7.3.3 ([#904](https://github.com/espadat-studio/auberge/pull/904))
- *(docs)* serve llms.txt so agents can read the docs in one fetch ([#903](https://github.com/espadat-studio/auberge/pull/903))

## [0.17.14](https://github.com/espadat-studio/auberge/compare/v0.17.13...v0.17.14) - 2026-09-16

### Other

- *(hermes)* bump to v2026.9.11 ([#901](https://github.com/espadat-studio/auberge/pull/901))
- open with the problem the tool solves, not its mechanism ([#900](https://github.com/espadat-studio/auberge/pull/900))
- *(galaxy)* make collection-install retries independent ([#899](https://github.com/espadat-studio/auberge/pull/899))
- *(docs)* bump the docs theme to v0.2.0 ([#897](https://github.com/espadat-studio/auberge/pull/897))
- add the espadat mark as favicon and site logo ([#895](https://github.com/espadat-studio/auberge/pull/895))

## [0.17.13](https://github.com/espadat-studio/auberge/compare/v0.17.12...v0.17.13) - 2026-09-16

### Other

- *(deps)* update jdx/hk to 2.0.1 ([#892](https://github.com/espadat-studio/auberge/pull/892))
- *(uv)* bump to 0.12.13 ([#891](https://github.com/espadat-studio/auberge/pull/891))
- *(immich)* bump to 3.2.2 ([#890](https://github.com/espadat-studio/auberge/pull/890))
- *(colporteur)* bump to 0.6.5 ([#889](https://github.com/espadat-studio/auberge/pull/889))
- release v0.17.12 ([#888](https://github.com/espadat-studio/auberge/pull/888))

## [0.17.12](https://github.com/espadat-studio/auberge/compare/v0.17.11...v0.17.12) - 2026-09-15

### Added

- *(docs)* serve a robots.txt that names the sitemap ([#885](https://github.com/espadat-studio/auberge/pull/885))

### Other

- *(colporteur)* bump to 0.6.4 ([#886](https://github.com/espadat-studio/auberge/pull/886))

## [0.17.11](https://github.com/espadat-studio/auberge/compare/v0.17.10...v0.17.11) - 2026-09-15

### Fixed

- *(hooks)* bump hk pkl schema to 2.0.0
- *(ci)* stop persisting git credentials in jobs that never push ([#869](https://github.com/espadat-studio/auberge/pull/869))
- *(ci)* bind workflow inputs to env and disable the node cache ([#866](https://github.com/espadat-studio/auberge/pull/866))

### Other

- *(docs)* update dependency @astrojs/starlight to v0.42.1 ([#883](https://github.com/espadat-studio/auberge/pull/883))
- *(hermes)* bump to v2026.9.7 ([#872](https://github.com/espadat-studio/auberge/pull/872))
- *(uv)* bump to 0.12.12 ([#875](https://github.com/espadat-studio/auberge/pull/875))
- *(navidrome)* bump to 0.64.0 ([#873](https://github.com/espadat-studio/auberge/pull/873))
- *(deps)* update taiki-e/install-action digest to 2ab4414 ([#881](https://github.com/espadat-studio/auberge/pull/881))
- *(renovate)* count depNameTemplate as a declaration
- *(deps)* update dependency java-jdk to v25.0.4+101.0.lts ([#882](https://github.com/espadat-studio/auberge/pull/882))
- *(deps)* update actions/setup-node action to v7 ([#877](https://github.com/espadat-studio/auberge/pull/877))
- *(deps)* update softprops/action-gh-release action to v3 ([#879](https://github.com/espadat-studio/auberge/pull/879))
- *(deps)* update amannn/action-semantic-pull-request action to v6 ([#878](https://github.com/espadat-studio/auberge/pull/878))
- *(deps)* update actions/setup-java action to v6 ([#876](https://github.com/espadat-studio/auberge/pull/876))
- *(immich)* bump to 3.2.1 ([#874](https://github.com/espadat-studio/auberge/pull/874))
- *(renovate)* pin hk and track both of its version pins
- *(opencode)* bump to 1.18.30 ([#870](https://github.com/espadat-studio/auberge/pull/870))
- *(uv)* bump to 0.12.11 ([#871](https://github.com/espadat-studio/auberge/pull/871))
- *(actions)* comment the auth action pin with its real tag
- *(memsearch)* bump to 0.4.20 ([#868](https://github.com/espadat-studio/auberge/pull/868))
- *(colporteur)* bump to 0.6.3 ([#867](https://github.com/espadat-studio/auberge/pull/867))
- *(actions)* pin every action to a full commit sha ([#865](https://github.com/espadat-studio/auberge/pull/865))
- point stale sripwoud/ references at the espadat-studio org ([#863](https://github.com/espadat-studio/auberge/pull/863))
- migrate the documentation site to Astro Starlight ([#862](https://github.com/espadat-studio/auberge/pull/862))
- *(release)* publish to crates.io via trusted publishing ([#859](https://github.com/espadat-studio/auberge/pull/859))

## [0.17.10](https://github.com/espadat-studio/auberge/compare/v0.17.9...v0.17.10) - 2026-09-11

### Fixed

- move docs site to auberge.espadat.com ([#857](https://github.com/espadat-studio/auberge/pull/857))

## [0.17.9](https://github.com/sripwoud/auberge/compare/v0.17.8...v0.17.9) - 2026-09-11

### Other

- *(immich)* bump to 3.2.0 ([#855](https://github.com/sripwoud/auberge/pull/855))

## [0.17.8](https://github.com/sripwoud/auberge/compare/v0.17.7...v0.17.8) - 2026-09-10

### Other

- *(aoe)* bump to 1.16.0 ([#853](https://github.com/sripwoud/auberge/pull/853))
- *(uv)* bump to 0.12.10 ([#852](https://github.com/sripwoud/auberge/pull/852))
- *(opencode)* bump to 1.18.29 ([#850](https://github.com/sripwoud/auberge/pull/850))
- *(freshrss)* bump to 1.30.0 ([#851](https://github.com/sripwoud/auberge/pull/851))
- *(paperless)* bump to 3.1.3 ([#848](https://github.com/sripwoud/auberge/pull/848))

## [0.17.7](https://github.com/sripwoud/auberge/compare/v0.17.6...v0.17.7) - 2026-09-08

### Added

- *(baikal)* nudge a reach-out event when a contact's cadence lapses ([#846](https://github.com/sripwoud/auberge/pull/846))

## [0.17.6](https://github.com/sripwoud/auberge/compare/v0.17.5...v0.17.6) - 2026-09-08

### Other

- *(colporteur)* bump to 0.6.2 ([#843](https://github.com/sripwoud/auberge/pull/843))

## [0.17.5](https://github.com/sripwoud/auberge/compare/v0.17.4...v0.17.5) - 2026-09-07

### Other

- *(bichon)* bump to 2.0.3 ([#841](https://github.com/sripwoud/auberge/pull/841))

## [0.17.4](https://github.com/sripwoud/auberge/compare/v0.17.3...v0.17.4) - 2026-09-03

### Other

- *(colporteur)* bump to 0.6.1 ([#839](https://github.com/sripwoud/auberge/pull/839))
- group release output writes into one redirect ([#838](https://github.com/sripwoud/auberge/pull/838))
- *(renovate)* soak churny app releases for 5 days ([#837](https://github.com/sripwoud/auberge/pull/837))

## [0.17.3](https://github.com/sripwoud/auberge/compare/v0.17.2...v0.17.3) - 2026-09-03

### Other

- *(cli)* fence dead_code suppression out of src ([#836](https://github.com/sripwoud/auberge/pull/836))
- *(prompt)* confine dialoguer to prompt.rs ([#835](https://github.com/sripwoud/auberge/pull/835))
- *(bichon)* fence the stale sidecar command string ([#834](https://github.com/sripwoud/auberge/pull/834))
- *(deps)* replace skim with dialoguer fuzzy-select ([#833](https://github.com/sripwoud/auberge/pull/833))
- *(ansible)* delete the remove-radicale migration ([#832](https://github.com/sripwoud/auberge/pull/832))
- *(inventory)* pin the quoted-string port form ([#831](https://github.com/sripwoud/auberge/pull/831))
- *(cli)* flatten the duplicated --output arg ([#828](https://github.com/sripwoud/auberge/pull/828))
- *(bichon)* make the rescan command asserts hold literals ([#829](https://github.com/sripwoud/auberge/pull/829))
- *(aoe)* bump to 1.15.3 ([#821](https://github.com/sripwoud/auberge/pull/821))
- *(opencode)* bump to 1.18.27 ([#822](https://github.com/sripwoud/auberge/pull/822))
- *(cli)* delete the unread crate surface ([#825](https://github.com/sripwoud/auberge/pull/825))
- *(deps)* drop openssl and ansible-rs, put cloudflare on rustls ([#823](https://github.com/sripwoud/auberge/pull/823))
- *(aoe)* show a one-command pairing wrapper ([#813](https://github.com/sripwoud/auberge/pull/813))

## [0.17.2](https://github.com/sripwoud/auberge/compare/v0.17.1...v0.17.2) - 2026-09-02

### Fixed

- *(ingress-gate)* flush handlers before checking ingress ([#812](https://github.com/sripwoud/auberge/pull/812))
- *(aoe)* define the missing Restart caddy handler ([#809](https://github.com/sripwoud/auberge/pull/809))

## [0.17.1](https://github.com/sripwoud/auberge/compare/v0.17.0...v0.17.1) - 2026-09-02

### Fixed

- *(deploy)* offer standalone playbooks in the interactive selector ([#804](https://github.com/sripwoud/auberge/pull/804))

### Other

- *(uv)* bump to 0.12.9 ([#806](https://github.com/sripwoud/auberge/pull/806))
- *(opencode)* bump to 1.18.26 ([#805](https://github.com/sripwoud/auberge/pull/805))

## [0.17.0](https://github.com/sripwoud/auberge/compare/v0.16.5...v0.17.0) - 2026-09-01

### Added

- *(ruche)* deploy the agent tier as one guarded composition ([#801](https://github.com/sripwoud/auberge/pull/801))
- *(host)* prefer a host's tailnet address for the ssh transport ([#798](https://github.com/sripwoud/auberge/pull/798))
- *(aoe)* agent dashboard, tailnet-only at essaim ([#796](https://github.com/sripwoud/auberge/pull/796))
- *(dns)* agent tier holds its own Cloudflare zone and token ([#792](https://github.com/sripwoud/auberge/pull/792))
- *(opencode)* install the runtime with a fenced permission baseline ([#778](https://github.com/sripwoud/auberge/pull/778))
- *(memsearch)* a box-global agent memory store with off-box egress ([#782](https://github.com/sripwoud/auberge/pull/782))
- *(headscale)* mint the enrollment key per run, drop the config key ([#777](https://github.com/sripwoud/auberge/pull/777))
- *(host)* a host's tailnet trust tier is its own field ([#773](https://github.com/sripwoud/auberge/pull/773))
- *(headscale)* roll out the ACL policy via a bridge, with executable acceptance ([#772](https://github.com/sripwoud/auberge/pull/772))
- *(headscale)* tag an already-enrolled node from the CLI ([#771](https://github.com/sripwoud/auberge/pull/771))
- *(dns)* resolve a tailnet-only app's address per app, not per host ([#761](https://github.com/sripwoud/auberge/pull/761))
- *(config)* host-scoped overrides via [hosts.<name>] ([#758](https://github.com/sripwoud/auberge/pull/758))
- *(github)* provision the machine user via `auberge github invite|verify` ([#748](https://github.com/sripwoud/auberge/pull/748))
- *(headscale)* deploy a tag-based ACL policy ([#750](https://github.com/sripwoud/auberge/pull/750))

### Fixed

- *(ssh)* migrate known_hosts aliases on the roster read ([#802](https://github.com/sripwoud/auberge/pull/802))
- *(backup)* arm the host-side deadman around restore's quiesce window ([#797](https://github.com/sripwoud/auberge/pull/797))
- *(ssh)* regenerate the ssh include from the roster write, not the command ([#795](https://github.com/sripwoud/auberge/pull/795))
- *(hosts)* preserve unrecognized fields on save ([#794](https://github.com/sripwoud/auberge/pull/794))
- *(backup)* report an unreachable host once, not once per app ([#789](https://github.com/sripwoud/auberge/pull/789))
- *(backup)* the deadman honors a host's configured become_method
- *(backup)* restart quiesced units when the driver process dies ([#779](https://github.com/sripwoud/auberge/pull/779))
- *(ssh)* honor a host's configured become_method ([#783](https://github.com/sripwoud/auberge/pull/783))
- *(bootstrap)* the bootstrap subcommand fails on a changed host key ([#766](https://github.com/sripwoud/auberge/pull/766))
- *(deploy)* query the tailnet resolver, not the app's own host ([#762](https://github.com/sripwoud/auberge/pull/762))
- *(host)* [**breaking**] derive the remote hostname from the host's name ([#757](https://github.com/sripwoud/auberge/pull/757))

### Other

- *(paperless)* bump to 3.1.2 ([#793](https://github.com/sripwoud/auberge/pull/793))
- *(ssh)* one resolved route to a host ([#791](https://github.com/sripwoud/auberge/pull/791))
- *(ssh)* a host's identity is its name, not its address ([#790](https://github.com/sripwoud/auberge/pull/790))
- *(actual)* bump to 26.9.0 ([#770](https://github.com/sripwoud/auberge/pull/770))
- *(blocky)* bump to 5.4.1 ([#749](https://github.com/sripwoud/auberge/pull/749))
- *(uv)* bump to 0.12.8 ([#763](https://github.com/sripwoud/auberge/pull/763))
- *(backup)* make offsite storage provider agnostic ([#759](https://github.com/sripwoud/auberge/pull/759))
- *(hermes)* bump to v2026.8.31 ([#754](https://github.com/sripwoud/auberge/pull/754))
- release v0.16.5 ([#737](https://github.com/sripwoud/auberge/pull/737))

## [0.16.5](https://github.com/sripwoud/auberge/compare/v0.16.4...v0.16.5) - 2026-08-31

### Fixed

- *(yourls)* serve from a dedicated php-fpm pool socket ([#734](https://github.com/sripwoud/auberge/pull/734))

### Other

- *(paperless)* bump to 3.1.1 ([#735](https://github.com/sripwoud/auberge/pull/735))

## [0.16.4](https://github.com/sripwoud/auberge/compare/v0.16.3...v0.16.4) - 2026-08-30

### Fixed

- *(headscale)* name the 15-minute window when register misses the cache ([#731](https://github.com/sripwoud/auberge/pull/731))

## [0.16.3](https://github.com/sripwoud/auberge/compare/v0.16.2...v0.16.3) - 2026-08-30

### Fixed

- *(headscale)* accept base64url auth ids in register ([#727](https://github.com/sripwoud/auberge/pull/727))

## [0.16.2](https://github.com/sripwoud/auberge/compare/v0.16.1...v0.16.2) - 2026-08-30

### Added

- *(headscale)* register approves a pending interactive enrollment ([#726](https://github.com/sripwoud/auberge/pull/726))

### Other

- *(yourls)* bump to 1.10.6 ([#723](https://github.com/sripwoud/auberge/pull/723))

## [0.16.1](https://github.com/sripwoud/auberge/compare/v0.16.0...v0.16.1) - 2026-08-29

### Added

- *(headscale)* add-key mints a pre-auth key for an existing user ([#719](https://github.com/sripwoud/auberge/pull/719))
- *(headscale)* push blocky as the tailnet's global nameserver ([#715](https://github.com/sripwoud/auberge/pull/715))
- *(headscale)* add the tailscale derp map as relay fallback ([#717](https://github.com/sripwoud/auberge/pull/717))

### Fixed

- *(headscale)* fail the deploy when the service cannot start ([#721](https://github.com/sripwoud/auberge/pull/721))
- *(headscale)* correct the CLI contract for the 0.29.3 the Host runs ([#714](https://github.com/sripwoud/auberge/pull/714))
- *(ansible)* make the headscale deploy gate real ([#718](https://github.com/sripwoud/auberge/pull/718))
- *(dns)* prompt with a host picker when set-all gets no --host/--ip ([#705](https://github.com/sripwoud/auberge/pull/705))

### Other

- *(ansible)* demand a probe of every app with a serving unit ([#722](https://github.com/sripwoud/auberge/pull/722))
- *(yourls)* bump to 1.10.5 ([#703](https://github.com/sripwoud/auberge/pull/703))
- *(adr)* record the self-hosted tailnet control-plane decision ([#713](https://github.com/sripwoud/auberge/pull/713))
- *(adr)* record why a PR's codeql leg cannot show the count change ([#702](https://github.com/sripwoud/auberge/pull/702))

## [0.16.0](https://github.com/sripwoud/auberge/compare/v0.15.18...v0.16.0) - 2026-08-28

### Added

- *(backup)* declare restore advice in the Backup Recipe ([#691](https://github.com/sripwoud/auberge/pull/691))

### Fixed

- *(backup)* tell an unreachable host apart from a missing service ([#697](https://github.com/sripwoud/auberge/pull/697))
- *(ansible)* answer two role variables no run could supply ([#689](https://github.com/sripwoud/auberge/pull/689))
- *(config)* resolve required keys from the Playbook Metas ([#687](https://github.com/sripwoud/auberge/pull/687))
- *(dns)* [**breaking**] report migrate's tailnet-only skips as data ([#685](https://github.com/sripwoud/auberge/pull/685))
- *(dns)* emit a JSON body on set-all dry runs and cancelled runs ([#683](https://github.com/sripwoud/auberge/pull/683))
- *(dns)* [**breaking**] reject --production on the subcommands that never read it ([#682](https://github.com/sripwoud/auberge/pull/682))

### Other

- *(backup)* give restore the session shape create has ([#700](https://github.com/sripwoud/auberge/pull/700))
- exclude rust #[cfg(test)] code from codeql extraction ([#699](https://github.com/sripwoud/auberge/pull/699))
- *(backup)* carve the freshrss opml pair into its own module ([#698](https://github.com/sripwoud/auberge/pull/698))
- *(backup)* inject the Backup Session's Progress ([#695](https://github.com/sripwoud/auberge/pull/695))
- *(ssh)* make the SshSession trait the only way to reach a Host ([#694](https://github.com/sripwoud/auberge/pull/694))
- *(uv)* bump to 0.12.7 ([#690](https://github.com/sripwoud/auberge/pull/690))
- stop the unit scan on the two shapes it cannot read
- read the fleet's unit files through one scan, and fence it ([#692](https://github.com/sripwoud/auberge/pull/692))
- *(cli)* add a library target the fences can import ([#688](https://github.com/sripwoud/auberge/pull/688))
- read the crate's source through one walk, and fence it ([#684](https://github.com/sripwoud/auberge/pull/684))
- *(ansible)* delete the wireguard role and its roster entry ([#681](https://github.com/sripwoud/auberge/pull/681))
- *(dns)* reach cloudflare through a crate-local seam ([#675](https://github.com/sripwoud/auberge/pull/675))
- *(hermes)* bump to v2026.8.27 ([#664](https://github.com/sripwoud/auberge/pull/664))

## [0.15.18](https://github.com/sripwoud/auberge/compare/v0.15.17...v0.15.18) - 2026-08-27

### Other

- fold the fence suite's last tree-enumerators and name accessors ([#661](https://github.com/sripwoud/auberge/pull/661))
- *(paperless)* bump to 3.1.0 ([#662](https://github.com/sripwoud/auberge/pull/662))
- fold the last two fence files onto the shared ansible walker ([#660](https://github.com/sripwoud/auberge/pull/660))

## [0.15.17](https://github.com/sripwoud/auberge/compare/v0.15.16...v0.15.17) - 2026-08-26

### Fixed

- *(deploy)* report the state a failed play left the app's units in ([#652](https://github.com/sripwoud/auberge/pull/652))
- *(ansible)* clear the failed state a removed unit leaves behind ([#647](https://github.com/sripwoud/auberge/pull/647))
- *(systemd)* let a unit that cannot start give up and be reported ([#650](https://github.com/sripwoud/auberge/pull/650))
- *(apt)* pin apache2 out of reach so php cannot pull it in ([#646](https://github.com/sripwoud/auberge/pull/646))
- *(radio)* point liquidsoap caches at the unit CacheDirectory ([#645](https://github.com/sripwoud/auberge/pull/645))
- *(grimmory)* stop scoring a clean SIGTERM shutdown as a failure ([#641](https://github.com/sripwoud/auberge/pull/641))
- *(radio)* install liquidsoap from the debian archive ([#639](https://github.com/sripwoud/auberge/pull/639))
- *(baikal)* parse the birthdays whose BDAY omits the year ([#638](https://github.com/sripwoud/auberge/pull/638))

### Other

- extract the ansible task walker the fences share ([#657](https://github.com/sripwoud/auberge/pull/657))
- admit every systemd unit type to the removed-unit fence ([#656](https://github.com/sripwoud/auberge/pull/656))
- *(uv)* bump to 0.12.6 ([#655](https://github.com/sripwoud/auberge/pull/655))
- run every declared shell harness and pin the list ([#651](https://github.com/sripwoud/auberge/pull/651))
- run the baikal python suites in mise and on every pr ([#648](https://github.com/sripwoud/auberge/pull/648))

## [0.15.16](https://github.com/sripwoud/auberge/compare/v0.15.15...v0.15.16) - 2026-08-24

### Fixed

- *(immich)* never re-own a directory the containers own ([#633](https://github.com/sripwoud/auberge/pull/633))
- *(grimmory)* deny the service write access to its install tree ([#632](https://github.com/sripwoud/auberge/pull/632))
- *(ansible)* address the extracted assets tree by its fingerprint ([#629](https://github.com/sripwoud/auberge/pull/629))

## [0.15.15](https://github.com/sripwoud/auberge/compare/v0.15.14...v0.15.15) - 2026-08-23

### Added

- *(config)* add --resolved flag to config get ([#626](https://github.com/sripwoud/auberge/pull/626))
- *(backup)* verify a Recipe's paths against the App that owns them ([#625](https://github.com/sripwoud/auberge/pull/625))

## [0.15.14](https://github.com/sripwoud/auberge/compare/v0.15.13...v0.15.14) - 2026-08-23

### Fixed

- *(bichon)* quiesce the archive timer across the backup window ([#623](https://github.com/sripwoud/auberge/pull/623))
- *(baikal)* decode blob calendar and card data in the birthday sync ([#622](https://github.com/sripwoud/auberge/pull/622))
- *(bichon)* back up the internal store alongside the eml archive ([#617](https://github.com/sripwoud/auberge/pull/617))

## [0.15.13](https://github.com/sripwoud/auberge/compare/v0.15.12...v0.15.13) - 2026-08-22

### Added

- *(backup)* dump mariadb databases for grimmory and yourls ([#614](https://github.com/sripwoud/auberge/pull/614))

### Fixed

- *(grimmory)* pin the jre to a full version so bumps reach it ([#613](https://github.com/sripwoud/auberge/pull/613))
- *(paperless)* stop the four workers across the release swap ([#610](https://github.com/sripwoud/auberge/pull/610))
- *(paperless)* run the post-restore migration inside the sudo boundary ([#612](https://github.com/sripwoud/auberge/pull/612))
- *(ansible)* restart php-fpm when a yourls checkout lands new code ([#609](https://github.com/sripwoud/auberge/pull/609))
- *(hermes)* restart the gateway when the venv it execs is rebuilt ([#606](https://github.com/sripwoud/auberge/pull/606))
- *(ansible)* restart what runs an artifact the deploy just replaced ([#601](https://github.com/sripwoud/auberge/pull/601))

## [0.15.12](https://github.com/sripwoud/auberge/compare/v0.15.11...v0.15.12) - 2026-08-22

### Fixed

- *(ansible)* ground every installed-version marker in its artifact ([#600](https://github.com/sripwoud/auberge/pull/600))
- *(ansible)* flush handlers before a readiness probe reads the service ([#598](https://github.com/sripwoud/auberge/pull/598))
- *(grimmory)* version the jar filename so a bump lands on a new dest ([#597](https://github.com/sripwoud/auberge/pull/597))
- *(grimmory)* re-download app.jar when it is missing ([#592](https://github.com/sripwoud/auberge/pull/592))

## [0.15.11](https://github.com/sripwoud/auberge/compare/v0.15.10...v0.15.11) - 2026-08-22

### Fixed

- *(grimmory)* stop deleting the api's own static resources ([#590](https://github.com/sripwoud/auberge/pull/590))
- *(grimmory)* build the frontend on node 24 like upstream ([#588](https://github.com/sripwoud/auberge/pull/588))
- *(grimmory)* bundle frontend dist into the jar and assert it shipped ([#587](https://github.com/sripwoud/auberge/pull/587))
- *(fail2ban)* never ban operator, tailnet, or inventory host ips ([#583](https://github.com/sripwoud/auberge/pull/583))

### Other

- *(blocky)* bump to 5.4.0 ([#585](https://github.com/sripwoud/auberge/pull/585))

## [0.15.10](https://github.com/sripwoud/auberge/compare/v0.15.9...v0.15.10) - 2026-08-21

### Fixed

- *(immich)* add role to apps.yml roster

## [0.15.9](https://github.com/sripwoud/auberge/compare/v0.15.8...v0.15.9) - 2026-08-21

### Fixed

- *(baikal)* load the php-fpm pool by unshadowing the restart handler ([#579](https://github.com/sripwoud/auberge/pull/579))
- *(backup)* restore every path the staged backup holds ([#578](https://github.com/sripwoud/auberge/pull/578))
- *(caddy)* fail the deploy when a restart leaves ingress down ([#576](https://github.com/sripwoud/auberge/pull/576))
- *(backup)* pass memory-budget vars to restore's playbook phase ([#573](https://github.com/sripwoud/auberge/pull/573))

### Other

- *(hermes)* bump to v2026.8.19 ([#577](https://github.com/sripwoud/auberge/pull/577))
- *(examples)* make the prune script fully tool-agnostic ([#575](https://github.com/sripwoud/auberge/pull/575))

## [0.15.8](https://github.com/sripwoud/auberge/compare/v0.15.7...v0.15.8) - 2026-08-21

### Added

- *(immich)* back up on-host to b2 with an append-only restic key ([#567](https://github.com/sripwoud/auberge/pull/567))

### Fixed

- *(apt)* drop blanket stable pin that buried trixie-updates ([#565](https://github.com/sripwoud/auberge/pull/565))

### Other

- *(adr)* grant containers as per-app exceptions, retitle the no-docker stance ([#564](https://github.com/sripwoud/auberge/pull/564))

## [0.15.7](https://github.com/sripwoud/auberge/compare/v0.15.6...v0.15.7) - 2026-08-21

### Added

- *(immich)* deploy via docker compose wrapped in a systemd unit ([#560](https://github.com/sripwoud/auberge/pull/560))

### Fixed

- *(calibre)* add role to apps.yml roster ([#561](https://github.com/sripwoud/auberge/pull/561))

## [0.15.6](https://github.com/sripwoud/auberge/compare/v0.15.5...v0.15.6) - 2026-08-21

### Fixed

- *(yourls)* bootstrap db init via load-yourls.php ([#556](https://github.com/sripwoud/auberge/pull/556))

## [0.15.5](https://github.com/sripwoud/auberge/compare/v0.15.4...v0.15.5) - 2026-08-21

### Fixed

- *(backup)* prompt for restore apps instead of stale hardcoded list ([#553](https://github.com/sripwoud/auberge/pull/553))

## [0.15.4](https://github.com/sripwoud/auberge/compare/v0.15.3...v0.15.4) - 2026-08-20

### Fixed

- *(blocky)* flush handlers before probing the tailscale listener ([#547](https://github.com/sripwoud/auberge/pull/547))

## [0.15.3](https://github.com/sripwoud/auberge/compare/v0.15.2...v0.15.3) - 2026-08-20

### Fixed

- *(ansible)* surface fatal task lines when a play fails ([#545](https://github.com/sripwoud/auberge/pull/545))
- *(blocky)* skip lego's recursive-nameserver propagation check ([#543](https://github.com/sripwoud/auberge/pull/543))

## [0.15.2](https://github.com/sripwoud/auberge/compare/v0.15.1...v0.15.2) - 2026-08-20

### Added

- *(host)* maintain a cli-owned ssh config include ([#540](https://github.com/sripwoud/auberge/pull/540))

### Fixed

- *(bootstrap)* show provider firewall confirmation before connecting ([#539](https://github.com/sripwoud/auberge/pull/539))
- *(bootstrap)* remove dead localhost validation play ([#538](https://github.com/sripwoud/auberge/pull/538))
- *(bootstrap)* explain that the ssh password prompt wants a login password ([#536](https://github.com/sripwoud/auberge/pull/536))
- *(bootstrap)* isolate ssh port test and re-fail swallowed rescue ([#535](https://github.com/sripwoud/auberge/pull/535))

## [0.15.1](https://github.com/sripwoud/auberge/compare/v0.15.0...v0.15.1) - 2026-08-20

### Added

- *(infrastructure)* normalize locale/timezone and guarantee python3 ([#526](https://github.com/sripwoud/auberge/pull/526))

### Fixed

- *(bootstrap)* default ip prompt to host address and validate input ([#529](https://github.com/sripwoud/auberge/pull/529))

## [0.15.0](https://github.com/sripwoud/auberge/compare/v0.14.29...v0.15.0) - 2026-08-20

### Added

- *(host)* add rename subcommand ([#524](https://github.com/sripwoud/auberge/pull/524))
- *(host)* allow editing the ssh key via host edit ([#523](https://github.com/sripwoud/auberge/pull/523))
- *(ssh)* [**breaking**] restructure key layout to identities/{host}/{user} ([#521](https://github.com/sripwoud/auberge/pull/521))
- *(syncthing)* back up device identity via playbook meta ([#516](https://github.com/sripwoud/auberge/pull/516))

### Fixed

- *(sync)* resolve hermes ssh_key through the tiered resolver ([#522](https://github.com/sripwoud/auberge/pull/522))
- *(cli)* emit hosts.toml tags as groups in the generated inventory ([#514](https://github.com/sripwoud/auberge/pull/514))

## [0.14.29](https://github.com/sripwoud/auberge/compare/v0.14.28...v0.14.29) - 2026-08-19

### Other

- *(bichon)* bump to 2.0.2 ([#509](https://github.com/sripwoud/auberge/pull/509))
- *(hermes)* bump to v2026.8.18 ([#507](https://github.com/sripwoud/auberge/pull/507))

## [0.14.28](https://github.com/sripwoud/auberge/compare/v0.14.27...v0.14.28) - 2026-08-17

### Other

- bump jdx/mise-action to v4 ([#506](https://github.com/sripwoud/auberge/pull/506))
- *(colporteur)* bump to 0.6.0 ([#504](https://github.com/sripwoud/auberge/pull/504))
- *(hermes)* bump to v2026.8.16.2 ([#503](https://github.com/sripwoud/auberge/pull/503))
- bump actions/checkout to v7 ([#502](https://github.com/sripwoud/auberge/pull/502))

## [0.14.27](https://github.com/sripwoud/auberge/compare/v0.14.26...v0.14.27) - 2026-08-17

### Fixed

- *(backup)* stop verify leaking a stale restic lock per matching run ([#499](https://github.com/sripwoud/auberge/pull/499))

### Other

- *(renovate-checksums)* push digests with a github app token ([#501](https://github.com/sripwoud/auberge/pull/501))
- *(release)* authenticate release-plz with a github app token ([#500](https://github.com/sripwoud/auberge/pull/500))
- *(uv)* bump to 0.12.5 ([#496](https://github.com/sripwoud/auberge/pull/496))
- *(hermes)* bump to v2026.8.16 ([#495](https://github.com/sripwoud/auberge/pull/495))
- *(cli)* fix select's self-defeating examples and stale playbook path

## [0.14.26](https://github.com/sripwoud/auberge/compare/v0.14.25...v0.14.26) - 2026-08-13

### Fixed

- *(sync)* exclude hidden entries from the music library sync ([#493](https://github.com/sripwoud/auberge/pull/493))

## [0.14.25](https://github.com/sripwoud/auberge/compare/v0.14.24...v0.14.25) - 2026-08-12

### Other

- *(radio)* install liquidsoap 2.4.5 from upstream trixie deb ([#490](https://github.com/sripwoud/auberge/pull/490))

## [0.14.24](https://github.com/sripwoud/auberge/compare/v0.14.23...v0.14.24) - 2026-08-12

### Added

- *(radio)* add password-gated icecast streams from m3u stations ([#489](https://github.com/sripwoud/auberge/pull/489))
- *(cli)* show a progress bar and ETA during music sync ([#487](https://github.com/sripwoud/auberge/pull/487))

### Fixed

- *(baikal)* stop busy blocker example duplicating past feed events

## [0.14.23](https://github.com/sripwoud/auberge/compare/v0.14.22...v0.14.23) - 2026-08-12

### Added

- *(cli)* declare per-unit app memory budgets in playbook meta ([#483](https://github.com/sripwoud/auberge/pull/483))

### Fixed

- *(baikal)* interpret floating busy-feed times in the operator timezone ([#485](https://github.com/sripwoud/auberge/pull/485))
- *(navidrome)* stop exposing transcoding profile editor in the UI ([#479](https://github.com/sripwoud/auberge/pull/479))

### Other

- *(adr)* make radio broadcast opt-in by directory

## [0.14.22](https://github.com/sripwoud/auberge/compare/v0.14.21...v0.14.22) - 2026-08-12

### Fixed

- *(cli)* document sync music's ~/Music source default in --help ([#475](https://github.com/sripwoud/auberge/pull/475))
- *(cli)* describe the 6 subcommands that render blank in --help ([#477](https://github.com/sripwoud/auberge/pull/477))

## [0.14.21](https://github.com/sripwoud/auberge/compare/v0.14.20...v0.14.21) - 2026-08-11

### Fixed

- *(output)* surface subprocess stderr in run_piped failures ([#474](https://github.com/sripwoud/auberge/pull/474))
- *(cli)* draw sync music's host picker; split the 3 no-pick states ([#473](https://github.com/sripwoud/auberge/pull/473))
- *(sync)* music always exits 23 setting times on /srv/music ([#471](https://github.com/sripwoud/auberge/pull/471))

## [0.14.20](https://github.com/sripwoud/auberge/compare/v0.14.19...v0.14.20) - 2026-08-11

### Added

- *(gokapi)* brand as Partage with a custom theme and favicon ([#354](https://github.com/sripwoud/auberge/pull/354))

### Fixed

- *(gokapi)* stop shipping personal branding as the role default ([#467](https://github.com/sripwoud/auberge/pull/467))

## [0.14.19](https://github.com/sripwoud/auberge/compare/v0.14.18...v0.14.19) - 2026-08-11

### Other

- *(headscale)* bump to 0.29.3 ([#445](https://github.com/sripwoud/auberge/pull/445))

## [0.14.18](https://github.com/sripwoud/auberge/compare/v0.14.17...v0.14.18) - 2026-08-11

### Fixed

- *(bichon)* dedup archive downloads on canonical Message-ID ([#464](https://github.com/sripwoud/auberge/pull/464))

### Other

- *(headscale)* bump to 0.28.0 ([#437](https://github.com/sripwoud/auberge/pull/437))

## [0.14.17](https://github.com/sripwoud/auberge/compare/v0.14.16...v0.14.17) - 2026-08-11

### Added

- *(versions)* report Tool Versions, not just App Versions ([#461](https://github.com/sripwoud/auberge/pull/461))

### Fixed

- *(bichon)* port role to v2 release layout and bump to 2.0.1 ([#462](https://github.com/sripwoud/auberge/pull/462))
- *(paperless)* point post_restore_command at the real venv path ([#460](https://github.com/sripwoud/auberge/pull/460))
- *(bichon)* parse v2 account and mailbox reads in reconcile-folders ([#459](https://github.com/sripwoud/auberge/pull/459))
- *(paperless)* role changes required for the 3.0.5 bump ([#456](https://github.com/sripwoud/auberge/pull/456))

### Other

- *(headscale)* bump to 0.27.1 ([#436](https://github.com/sripwoud/auberge/pull/436))
- *(paperless)* bump to 3.0.5 ([#432](https://github.com/sripwoud/auberge/pull/432))

## [0.14.16](https://github.com/sripwoud/auberge/compare/v0.14.15...v0.14.16) - 2026-08-11

### Added

- *(cli)* add shell completions subcommand ([#449](https://github.com/sripwoud/auberge/pull/449))
- *(blocky)* port lego invocations to v5 CLI and bump to 5.3.1 ([#447](https://github.com/sripwoud/auberge/pull/447))

### Fixed

- *(uv)* reinstall on version change so pinned bumps reach existing hosts ([#444](https://github.com/sripwoud/auberge/pull/444))

### Other

- *(adr)* record static shell completion decision
- *(blocky)* bump to 4.35.2 ([#434](https://github.com/sripwoud/auberge/pull/434))

## [0.14.15](https://github.com/sripwoud/auberge/compare/v0.14.14...v0.14.15) - 2026-08-11

### Fixed

- *(cli)* tell operators how to deploy a Substrate App ([#443](https://github.com/sripwoud/auberge/pull/443))
- *(cli)* force untagged infra run when app and substrate tags mix ([#441](https://github.com/sripwoud/auberge/pull/441))

## [0.14.14](https://github.com/sripwoud/auberge/compare/v0.14.13...v0.14.14) - 2026-08-11

### Fixed

- *(renovate)* split headscale bumps into one PR per minor
- *(headscale)* step to 0.26.1 instead of skipping to 0.29.3
- *(renovate)* emit build-prefixed bumps so release-plz releases them

### Other

- *(uv)* bump to 0.12.3 ([#429](https://github.com/sripwoud/auberge/pull/429))
- *(hermes)* bump to v2026.8.3 ([#428](https://github.com/sripwoud/auberge/pull/428))
- *(blocky)* bump to 0.34.0 ([#433](https://github.com/sripwoud/auberge/pull/433))
- *(headscale)* bump to 0.29.3 ([#427](https://github.com/sripwoud/auberge/pull/427))
- *(yourls)* bump to 1.10.4 ([#426](https://github.com/sripwoud/auberge/pull/426))
- *(paperless)* bump to 2.20.15 ([#425](https://github.com/sripwoud/auberge/pull/425))
- *(colporteur)* bump to 0.5.1 ([#424](https://github.com/sripwoud/auberge/pull/424))
- *(caddy)* bump to v0.1.2 ([#421](https://github.com/sripwoud/auberge/pull/421))
- *(actual)* bump to 26.8.1 ([#420](https://github.com/sripwoud/auberge/pull/420))

## [0.14.13](https://github.com/sripwoud/auberge/compare/v0.14.12...v0.14.13) - 2026-08-11

### Added

- *(bichon)* verify expunge coverage by message identity ([#419](https://github.com/sripwoud/auberge/pull/419))
- *(baikal)* make the role upgrade-capable, bump to 0.12.1 ([#418](https://github.com/sripwoud/auberge/pull/418))
- *(cli)* add auberge versions to report App Version drift ([#415](https://github.com/sripwoud/auberge/pull/415))

### Fixed

- *(ansible)* pin freshrss, navidrome, baikal and blocky App Versions ([#416](https://github.com/sripwoud/auberge/pull/416))

### Other

- cover App Versions, drift monitoring, and baikal upgrades
- *(cli)* document the auberge versions command
- *(meta)* declare App Versions in Playbook Meta, inject at deploy ([#414](https://github.com/sripwoud/auberge/pull/414))
- *(renovate)* automate Pinned version bumps in role defaults ([#412](https://github.com/sripwoud/auberge/pull/412))
- *(adr)* version apps in playbook meta
- *(examples)* sweep only the accounts --account names ([#407](https://github.com/sripwoud/auberge/pull/407))
- *(examples)* scan an account's sidecars once, not once per folder ([#406](https://github.com/sripwoud/auberge/pull/406))
- *(readme)* list Actual Budget in the app stack
- *(actual)* document the Actual Budget sync server

## [0.14.12](https://github.com/sripwoud/auberge/compare/v0.14.11...v0.14.12) - 2026-08-03

### Added

- *(actual)* deploy the Actual Budget sync server ([#403](https://github.com/sripwoud/auberge/pull/403))

### Other

- *(examples)* add an expunge sweep to bichon-expunge ([#404](https://github.com/sripwoud/auberge/pull/404))

## [0.14.11](https://github.com/sripwoud/auberge/compare/v0.14.10...v0.14.11) - 2026-08-03

### Fixed

- *(cockpit)* mask networkd wait-online under NetworkManager renderer ([#401](https://github.com/sripwoud/auberge/pull/401))

### Other

- *(context)* only a Synced Folder is an eligible expunge target
- *(examples)* expunge only Synced Folders, asked from reconcile
- *(examples)* pick the expunge folder from a menu, check it early

## [0.14.10](https://github.com/sripwoud/auberge/compare/v0.14.9...v0.14.10) - 2026-07-31

### Added

- *(bichon)* add rescan command to re-archive backdated mail ([#399](https://github.com/sripwoud/auberge/pull/399))
- *(bichon)* alert when a mailbox cache rebuild purges the internal store ([#396](https://github.com/sripwoud/auberge/pull/396))

### Fixed

- *(bichon)* refuse to archive a body that is not a message ([#398](https://github.com/sripwoud/auberge/pull/398))
- *(cli)* re-extract ansible assets when the embedded tree changes ([#397](https://github.com/sripwoud/auberge/pull/397))
- *(bichon)* key archive dedup on Message-ID, not envelope id ([#391](https://github.com/sripwoud/auberge/pull/391))

## [0.14.9](https://github.com/sripwoud/auberge/compare/v0.14.8...v0.14.9) - 2026-07-29

### Added

- *(bichon)* restore archived mail with folders and tags ([#387](https://github.com/sripwoud/auberge/pull/387))

### Fixed

- *(bichon)* make archived files group-readable ([#385](https://github.com/sripwoud/auberge/pull/385))

### Other

- update ADR and context:wq
- *(examples)* stop bichon-expunge stalling on a himalaya prompt
- *(examples)* preflight bichon-expunge before it prompts

## [0.14.8](https://github.com/sripwoud/auberge/compare/v0.14.7...v0.14.8) - 2026-07-29

### Added

- *(backup)* verify the newest snapshot holding the app ([#381](https://github.com/sripwoud/auberge/pull/381))

### Other

- enforce one ADR number per file and full index coverage
- *(adr)* index every per-decision ADR in meta/adr.md
- *(adr)* renumber CodeQL cleartext-logging ADR to 0011
- *(adr)* merge duplicate ADR-0007 files into one

## [0.14.7](https://github.com/sripwoud/auberge/compare/v0.14.6...v0.14.7) - 2026-07-29

### Added

- *(backup)* add verify command for offsite snapshot freshness ([#377](https://github.com/sripwoud/auberge/pull/377))

### Other

- *(deps)* bump quinn-proto from 0.11.14 to 0.11.16 in the cargo group across 1 directory ([#378](https://github.com/sripwoud/auberge/pull/378))
- *(examples)* make bichon-expunge interactive and guard-railed ([#376](https://github.com/sripwoud/auberge/pull/376))

## [0.14.6](https://github.com/sripwoud/auberge/compare/v0.14.5...v0.14.6) - 2026-07-27

### Fixed

- *(backup)* make restic prune actually forget old snapshots ([#372](https://github.com/sripwoud/auberge/pull/372))

## [0.14.5](https://github.com/sripwoud/auberge/compare/v0.14.4...v0.14.5) - 2026-07-19

### Added

- *(cli)* make standalone playbooks reachable via ansible run -t ([#369](https://github.com/sripwoud/auberge/pull/369))

### Fixed

- *(cli)* resolve bare playbook name in ansible run -p ([#364](https://github.com/sripwoud/auberge/pull/364))
- *(hermes)* gate standalone playbook on hermes group membership ([#366](https://github.com/sripwoud/auberge/pull/366))

### Other

- suppress rust/cleartext-logging via advanced CodeQL setup ([#370](https://github.com/sripwoud/auberge/pull/370))
- *(deps)* resolve dependabot alerts for serde_with and atty ([#367](https://github.com/sripwoud/auberge/pull/367))
- fmt
- fix internal links for Docsify root-relative resolution ([#362](https://github.com/sripwoud/auberge/pull/362))

## [0.14.4](https://github.com/sripwoud/auberge/compare/v0.14.3...v0.14.4) - 2026-06-20

### Added

- *(swap)* provision 4G swap file via infrastructure playbook ([#360](https://github.com/sripwoud/auberge/pull/360))

### Fixed

- *(hooks)* bump hk config schema to 1.47.0 ([#359](https://github.com/sripwoud/auberge/pull/359))

## [0.14.3](https://github.com/sripwoud/auberge/compare/v0.14.2...v0.14.3) - 2026-06-10

### Added

- *(baikal)* host-sanitized Busy Feed (Baikal + optional iCloud) behind a token ([#355](https://github.com/sripwoud/auberge/pull/355))

### Fixed

- *(blocky)* skip api.tailscale.com DNS calls on Headscale tailnets ([#357](https://github.com/sripwoud/auberge/pull/357))

## [0.14.2](https://github.com/sripwoud/auberge/compare/v0.14.1...v0.14.2) - 2026-05-20

### Fixed

- *(gokapi)* set MaxFileSizeMB and MaxMemory to unblock uploads ([#353](https://github.com/sripwoud/auberge/pull/353))
- *(gokapi)* set RedirectUrl to avoid root URL meta-refresh loop ([#352](https://github.com/sripwoud/auberge/pull/352))
- *(gokapi)* GOKAPI_PORT env must be bare digits (parsed as int) ([#350](https://github.com/sripwoud/auberge/pull/350))

## [0.14.1](https://github.com/sripwoud/auberge/compare/v0.14.0...v0.14.1) - 2026-05-20

### Fixed

- *(gokapi)* bind address requires colon prefix (:PORT) ([#348](https://github.com/sripwoud/auberge/pull/348))

### Other

- update gokapi page

## [0.14.0](https://github.com/sripwoud/auberge/compare/v0.13.0...v0.14.0) - 2026-05-20

### Added

- *(gokapi)* [**breaking**] headless bootstrap via templated config + --deployment-password ([#346](https://github.com/sripwoud/auberge/pull/346))

### Other

- *(deps)* bump openssl from 0.10.79 to 0.10.80 in the cargo group across 1 directory ([#342](https://github.com/sripwoud/auberge/pull/342))

## [0.13.0](https://github.com/sripwoud/auberge/compare/v0.12.3...v0.13.0) - 2026-05-20

### Added

- *(gokapi)* [**breaking**] add public app for expiring-link file sharing; remove webdav ([#339](https://github.com/sripwoud/auberge/pull/339))

### Fixed

- *(config)* source `config set` picker from key registry ([#340](https://github.com/sripwoud/auberge/pull/340))

## [0.12.3](https://github.com/sripwoud/auberge/compare/v0.12.2...v0.12.3) - 2026-05-18

### Fixed

- *(caddy)* order after tailscaled and auto-restart on failure ([#337](https://github.com/sripwoud/auberge/pull/337))
- *(bichon)* tolerate empty response body on sync_folders apply ([#335](https://github.com/sripwoud/auberge/pull/335))

## [0.12.2](https://github.com/sripwoud/auberge/compare/v0.12.1...v0.12.2) - 2026-05-08

### Fixed

- *(bichon)* decode real API response shapes in reconcile-folders

### Other

- compress docs
- update ADR

## [0.12.1](https://github.com/sripwoud/auberge/compare/v0.12.0...v0.12.1) - 2026-05-08

### Added

- *(bichon)* add reconcile-folders command ([#331](https://github.com/sripwoud/auberge/pull/331))

### Other

- *(bichon)* first-time setup and archived-then-expunge playbook ([#330](https://github.com/sripwoud/auberge/pull/330))

## [0.12.0](https://github.com/sripwoud/auberge/compare/v0.11.0...v0.12.0) - 2026-05-06

### Added

- *(bichon)* [**breaking**] replace internal-store backup with hourly EML archive ([#326](https://github.com/sripwoud/auberge/pull/326))

### Fixed

- *(caddy)* pin xcaddy plugins and rebuild on stamp drift ([#324](https://github.com/sripwoud/auberge/pull/324))

### Other

- *(deps)* bump openssl from 0.10.78 to 0.10.79 in the cargo group across 1 directory ([#322](https://github.com/sripwoud/auberge/pull/322))

## [0.11.0](https://github.com/sripwoud/auberge/compare/v0.10.4...v0.11.0) - 2026-05-06

### Added

- *(blocky)* publish public A record so DoT is reachable off-tailnet ([#321](https://github.com/sripwoud/auberge/pull/321))
- *(dns)* [**breaking**] skip tailnet-only apps in dns set-all ([#317](https://github.com/sripwoud/auberge/pull/317))

### Other

- *(ansible)* move blocky role into infrastructure.yml ([#318](https://github.com/sripwoud/auberge/pull/318))
- *(adr)* record substrate-app placement convention

## [0.10.4](https://github.com/sripwoud/auberge/compare/v0.10.3...v0.10.4) - 2026-05-05

### Added

- *(output)* wire --quiet flag to suppress chrome on human output ([#306](https://github.com/sripwoud/auberge/pull/306))
- *(cli)* add --output {human,json} for commands with load-bearing fields ([#297](https://github.com/sripwoud/auberge/pull/297))

### Fixed

- route chrome println! to stderr; add CI stdout-discipline guard ([#307](https://github.com/sripwoud/auberge/pull/307))
- *(blocky)* honor operator <app>_subdomain override in tailnet FQDN ([#310](https://github.com/sripwoud/auberge/pull/310))
- *(dns)* call existing get_resolved instead of nonexistent get_secret ([#309](https://github.com/sripwoud/auberge/pull/309))
- *(dns)* resolve cloudflare token via secret reference ([#305](https://github.com/sripwoud/auberge/pull/305))

### Other

- *(dns)* derive Public-App subdomain list from Playbook Metas ([#311](https://github.com/sripwoud/auberge/pull/311))
- *(adr)* record CLI structured-output decision (0004) ([#303](https://github.com/sripwoud/auberge/pull/303))
- *(lint)* address all clippy warnings ([#300](https://github.com/sripwoud/auberge/pull/300))

## [0.10.3](https://github.com/sripwoud/auberge/compare/v0.10.2...v0.10.3) - 2026-05-05

### Added

- runtime DNS verification at end of `auberge deploy` ([#296](https://github.com/sripwoud/auberge/pull/296))
- *(cli)* add --no-color flag and centralize color handling ([#298](https://github.com/sripwoud/auberge/pull/298))
- *(cli)* make positional args optional with interactive prompts ([#293](https://github.com/sripwoud/auberge/pull/293))
- *(dns)* add delete subcommand ([#292](https://github.com/sripwoud/auberge/pull/292))
- *(dns)* publish tailnet-only apps via blocky and headscale split-DNS ([#290](https://github.com/sripwoud/auberge/pull/290))

### Fixed

- *(bichon)* correct upstream release URL pattern ([#285](https://github.com/sripwoud/auberge/pull/285))

### Other

- *(dns)* drop Cloudflare records for paperless and cockpit ([#299](https://github.com/sripwoud/auberge/pull/299))
- update adr
- update adr

## [0.10.2](https://github.com/sripwoud/auberge/compare/v0.10.1...v0.10.2) - 2026-05-05

### Added

- *(dns)* auto-fill tailnet-only DNS overrides from host tailscale_ip cache ([#282](https://github.com/sripwoud/auberge/pull/282))

## [0.10.1](https://github.com/sripwoud/auberge/compare/v0.10.0...v0.10.1) - 2026-05-01

### Fixed

- *(release)* close race window between Release publish and binary upload ([#280](https://github.com/sripwoud/auberge/pull/280))

## [0.10.0](https://github.com/sripwoud/auberge/compare/v0.9.5...v0.10.0) - 2026-05-01

### Added

- *(progress)* add Progress trait, relocate parsers, slim output.rs ([#270](https://github.com/sripwoud/auberge/pull/270)) ([#275](https://github.com/sripwoud/auberge/pull/275))
- *(config)* [**breaking**] generate config init scaffold from Key Registry ([#274](https://github.com/sripwoud/auberge/pull/274))
- *(backup)* declarative Backup Recipe schema + RecipeExecutor + SshSession trait ([#271](https://github.com/sripwoud/auberge/pull/271))

### Other

- *(deps)* bump openssl from 0.10.75 to 0.10.78 in the cargo group across 1 directory ([#249](https://github.com/sripwoud/auberge/pull/249))
- *(backup)* add BackupSession multi-recipe orchestrator ([#269](https://github.com/sripwoud/auberge/pull/269)) ([#278](https://github.com/sripwoud/auberge/pull/278))
- *(models)* delete vestigial models module ([#266](https://github.com/sripwoud/auberge/pull/266)) ([#272](https://github.com/sripwoud/auberge/pull/272))
- *(config)* merge Config+UserConfig, add Preflight+PlaybookMeta, slim AnsibleRunner ([#267](https://github.com/sripwoud/auberge/pull/267))
- extract prompt and signal utilities, delete selector module ([#264](https://github.com/sripwoud/auberge/pull/264))
- *(config)* add key registry and playbook meta yaml loaders ([#263](https://github.com/sripwoud/auberge/pull/263))
- *(meta)* add mattpocock agent skill config

## [0.9.5](https://github.com/sripwoud/auberge/compare/v0.9.4...v0.9.5) - 2026-04-28

### Fixed

- *(backup)* keep push/prune running when some apps fail ([#256](https://github.com/sripwoud/auberge/pull/256))

## [0.9.4](https://github.com/sripwoud/auberge/compare/v0.9.3...v0.9.4) - 2026-04-27

### Fixed

- *(hermes)* gate role on host membership in 'hermes' group ([#254](https://github.com/sripwoud/auberge/pull/254))
- *(tailscale)* run status probe in check mode

### Other

- *(release)* add workflow_dispatch and recover from silent tag skip ([#255](https://github.com/sripwoud/auberge/pull/255))

## [0.9.3](https://github.com/sripwoud/auberge/compare/v0.9.2...v0.9.3) - 2026-04-26

### Added

- *(hermes)* make LLM provider configurable and compress context ([#248](https://github.com/sripwoud/auberge/pull/248))

### Other

- update README

## [0.9.2](https://github.com/sripwoud/auberge/compare/v0.9.1...v0.9.2) - 2026-04-22

### Added

- *(tgtg)* add Too Good To Go telegram bot deployment ([#245](https://github.com/sripwoud/auberge/pull/245))

### Fixed

- silence warnings for non-required config keys in flatten_for_ansible
- skip unresolvable config keys in flatten_for_ansible ([#246](https://github.com/sripwoud/auberge/pull/246))

## [0.9.1](https://github.com/sripwoud/auberge/compare/v0.9.0...v0.9.1) - 2026-04-16

### Added

- *(hermes)* add TELEGRAM_ALLOWED_USERS env var support ([#244](https://github.com/sripwoud/auberge/pull/244))
- *(hermes)* add --pull flag to `sync` command ([#241](https://github.com/sripwoud/auberge/pull/241))
- *(hermes)* manage config locally and add sync command ([#239](https://github.com/sripwoud/auberge/pull/239))

### Fixed

- *(hermes)* add missing playwright chromium dependencies ([#243](https://github.com/sripwoud/auberge/pull/243))

### Other

- add arrow key navigation between pages
- add mermaid rendering support
- link tools to internal app pages on homepage

## [0.9.0](https://github.com/sripwoud/auberge/compare/v0.8.6...v0.9.0) - 2026-04-15

### Added

- [**breaking**] remove openclaw feature ([#237](https://github.com/sripwoud/auberge/pull/237))

### Other

- add Hermes Agent to sidebar, READMEs, and fix 404

## [0.8.6](https://github.com/sripwoud/auberge/compare/v0.8.5...v0.8.6) - 2026-04-14

### Added

- add Hermes Agent deployment role ([#235](https://github.com/sripwoud/auberge/pull/235))

## [0.8.5](https://github.com/sripwoud/auberge/compare/v0.8.4...v0.8.5) - 2026-04-13

### Added

- *(backup)* failsafe service restart during backup ([#233](https://github.com/sripwoud/auberge/pull/233))

## [0.8.4](https://github.com/sripwoud/auberge/compare/v0.8.3...v0.8.4) - 2026-04-12

### Added

- *(cli)* add headscale user management command ([#231](https://github.com/sripwoud/auberge/pull/231))

## [0.8.3](https://github.com/sripwoud/auberge/compare/v0.8.2...v0.8.3) - 2026-04-06

### Added

- *(cli)* stream ansible task names during deploy and ansible subcommands ([#228](https://github.com/sripwoud/auberge/pull/228))
- *(cli)* show progress bars with ETA during backup commands ([#226](https://github.com/sripwoud/auberge/pull/226))
- *(cli)* add verbose mode with dimmed subprocess output ([#224](https://github.com/sripwoud/auberge/pull/224))

### Fixed

- *(cli)* read rsync and restic progress from stdout not stderr ([#229](https://github.com/sripwoud/auberge/pull/229))
- *(cockpit)* set NetworkManager as netplan renderer for PackageKit ([#227](https://github.com/sripwoud/auberge/pull/227))

### Other

- fix sidebar missing pages and broken link
- *(backup)* add sync subcommand to sidebar navigation

## [0.8.2](https://github.com/sripwoud/auberge/compare/v0.8.1...v0.8.2) - 2026-04-05

### Added

- *(cli)* add `sync` subcommand for full backup pipeline ([#217](https://github.com/sripwoud/auberge/pull/217))

### Fixed

- *(cli)* resolve `!` commands in restic config values ([#218](https://github.com/sripwoud/auberge/pull/218))

## [0.8.1](https://github.com/sripwoud/auberge/compare/v0.8.0...v0.8.1) - 2026-04-05

### Fixed

- *(grimmory)* set APP_VERSION in env to show correct version in UI
- *(grimmory)* raise systemd memory limits to 1200M
- *(grimmory)* add systemd memory limits to prevent OOM
- *(grimmory)* use fixed 768MB heap cap instead of RAM percentage

## [0.8.0](https://github.com/sripwoud/auberge/compare/v0.7.2...v0.8.0) - 2026-04-05

### Added

- [**breaking**] replace booklore with grimmory ([#214](https://github.com/sripwoud/auberge/pull/214))

### Fixed

- *(grimmory)* let gradle processResources handle frontend assets
- *(grimmory)* clear static dir before copying frontend build output
- *(grimmory)* fix build workflow for v2.3.0 source structure

## [0.7.2](https://github.com/sripwoud/auberge/compare/v0.7.1...v0.7.2) - 2026-03-20

### Fixed

- *(paperless)* download NLTK punkt_tab tokenizer during deployment

## [0.7.1](https://github.com/sripwoud/auberge/compare/v0.7.0...v0.7.1) - 2026-03-20

### Fixed

- *(paperless)* download NLTK stopwords corpus during deployment ([#210](https://github.com/sripwoud/auberge/pull/210))

## [0.7.0](https://github.com/sripwoud/auberge/compare/v0.6.17...v0.7.0) - 2026-03-19

### Added

- [**breaking**] remove vdirsyncer role and all related code

## [0.6.17](https://github.com/sripwoud/auberge/compare/v0.6.16...v0.6.17) - 2026-03-18

### Added

- *(vdirsyncer)* validate required config keys before running ansible ([#203](https://github.com/sripwoud/auberge/pull/203))

### Fixed

- *(vdirsyncer)* create calendar via SQLite INSERT instead of CalDAV MKCALENDAR ([#206](https://github.com/sripwoud/auberge/pull/206))
- *(vdirsyncer)* use curl --digest for MKCALENDAR ([#204](https://github.com/sripwoud/auberge/pull/204))

## [0.6.16](https://github.com/sripwoud/auberge/compare/v0.6.15...v0.6.16) - 2026-03-18

### Added

- *(vdirsyncer)* auto-create Baikal calendar on deploy ([#201](https://github.com/sripwoud/auberge/pull/201))

## [0.6.15](https://github.com/sripwoud/auberge/compare/v0.6.14...v0.6.15) - 2026-03-18

### Added

- *(config)* support shell command values with `!` prefix ([#200](https://github.com/sripwoud/auberge/pull/200))

### Fixed

- *(release)* use PAT for release-plz PR to trigger required CI checks

### Other

- *(vdirsyncer)* derive calendar ID from URL ([#197](https://github.com/sripwoud/auberge/pull/197))

## [0.6.14](https://github.com/sripwoud/auberge/compare/v0.6.13...v0.6.14) - 2026-03-15

### Fixed

- *(blocky)* resolve Tailscale-bound domains to Tailscale IP via customDNS ([#195](https://github.com/sripwoud/auberge/pull/195))

## [0.6.13](https://github.com/sripwoud/auberge/compare/v0.6.12...v0.6.13) - 2026-03-15

### Fixed

- *(paperless)* skip PDF/A archive for text-rich documents

### Other

- move ADR and roadmap to meta/, remove changelog from docs
- *(docs)* remove roadmap and architecture-decisions pages

## [0.6.12](https://github.com/sripwoud/auberge/compare/v0.6.11...v0.6.12) - 2026-03-14

### Fixed

- harden secret file permissions and add OpenClaw deploy validation ([#159](https://github.com/sripwoud/auberge/pull/159))

## [0.6.11](https://github.com/sripwoud/auberge/compare/v0.6.10...v0.6.11) - 2026-03-13

### Added

- add configurable hostname and admin user password ([#187](https://github.com/sripwoud/auberge/pull/187))

### Fixed

- include hardening.yml in tag resolution ([#192](https://github.com/sripwoud/auberge/pull/192))
- *(fail2ban)* use systemd backend for SSH jails ([#189](https://github.com/sripwoud/auberge/pull/189))

## [0.6.10](https://github.com/sripwoud/auberge/compare/v0.6.9...v0.6.10) - 2026-03-13

### Added

- automate Cloudflare DNS record creation in Ansible roles ([#181](https://github.com/sripwoud/auberge/pull/181))
- deploy `Cockpit` for web-based monitoring and control ([#180](https://github.com/sripwoud/auberge/pull/180))

### Fixed

- *(colporteur)* use plain HTTP for internal Caddy feed server

## [0.6.9](https://github.com/sripwoud/auberge/compare/v0.6.8...v0.6.9) - 2026-03-13

### Other

- *(colporteur)* bump to `0.5.0`

## [0.6.8](https://github.com/sripwoud/auberge/compare/v0.6.7...v0.6.8) - 2026-03-13

### Fixed

- *(colporteur)* set OPML temp file owner to freshrss user ([#183](https://github.com/sripwoud/auberge/pull/183))

### Other

- add comparison with self-hosting alternatives ([#182](https://github.com/sripwoud/auberge/pull/182))

## [0.6.7](https://github.com/sripwoud/auberge/compare/v0.6.6...v0.6.7) - 2026-03-13

### Added

- *(colporteur)* opt-in FreshRSS feed sync on deploy

### Fixed

- *(colporteur)* allow caddy to traverse data directory
- *(colporteur)* validate colporteur_subdomain before deployment ([#167](https://github.com/sripwoud/auberge/pull/167))

## [0.6.6](https://github.com/sripwoud/auberge/compare/v0.6.5...v0.6.6) - 2026-03-12

### Fixed

- *(colporteur)* resolve password commands before writing to secret files ([#165](https://github.com/sripwoud/auberge/pull/165))

## [0.6.5](https://github.com/sripwoud/auberge/compare/v0.6.4...v0.6.5) - 2026-03-12

### Fixed

- *(colporteur)* extract passwords from config instead of duplicating in auberge

## [0.6.4](https://github.com/sripwoud/auberge/compare/v0.6.3...v0.6.4) - 2026-03-12

### Fixed

- *(colporteur)* allow email-style account names in password rewriter
- *(colporteur)* guard cleanup task against undefined tempdir variable

## [0.6.3](https://github.com/sripwoud/auberge/compare/v0.6.2...v0.6.3) - 2026-03-12

### Added

- *(colporteur)* deploy IMAP passwords as sidecar secret files ([#158](https://github.com/sripwoud/auberge/pull/158))

## [0.6.2](https://github.com/sripwoud/auberge/compare/v0.6.1...v0.6.2) - 2026-03-12

### Fixed

- correct embedded asset extraction paths ([#155](https://github.com/sripwoud/auberge/pull/155))

## [0.6.1](https://github.com/sripwoud/auberge/compare/v0.6.0...v0.6.1) - 2026-03-12

### Other

- *(colporteur)* bump to `0.3.4`
- include `build` commit type in release trigger

## [0.6.0](https://github.com/sripwoud/auberge/compare/v0.5.0...v0.6.0) - 2026-03-12

### Added

- [**breaking**] embed full ansible directory for self-contained binary ([#147](https://github.com/sripwoud/auberge/pull/147))

### Other

- inject dev-mode flag to eliminate env var mutation ([#153](https://github.com/sripwoud/auberge/pull/153))
- move ensure_collections to playbook execution sites ([#152](https://github.com/sripwoud/auberge/pull/152))
- *(colporteur)* bump version to `0.3.3`
- update README and docs for deploy command and current app stack

## [0.5.0](https://github.com/sripwoud/auberge/compare/v0.4.7...v0.5.0) - 2026-03-12

### Added

- [**breaking**] add `deploy` command ([#145](https://github.com/sripwoud/auberge/pull/145))

### Fixed

- *(bichon)* align ansible role with upstream env vars and config ([#142](https://github.com/sripwoud/auberge/pull/142))
- clear skim terminal artifacts after interactive select ([#141](https://github.com/sripwoud/auberge/pull/141))

### Other

- update outdated sections ([#138](https://github.com/sripwoud/auberge/pull/138))

## [0.4.7](https://github.com/sripwoud/auberge/compare/v0.4.6...v0.4.7) - 2026-03-11

### Added

- interactively select `dns set` arguments ([#134](https://github.com/sripwoud/auberge/pull/134))

### Fixed

- flatten `Config` struct to match flat TOML format ([#135](https://github.com/sripwoud/auberge/pull/135))

### Other

- remove `zone_id` config option ([#136](https://github.com/sripwoud/auberge/pull/136))

## [0.4.6](https://github.com/sripwoud/auberge/compare/v0.4.5...v0.4.6) - 2026-03-11

### Added

- select interactively config options ([#130](https://github.com/sripwoud/auberge/pull/130))

### Other

- replace `primary_domain` config key with `domain` ([#132](https://github.com/sripwoud/auberge/pull/132))

## [0.4.5](https://github.com/sripwoud/auberge/compare/v0.4.4...v0.4.5) - 2026-03-11

### Added

- add vdirsyncer role for iCloud-to-Baikal calendar sync ([#128](https://github.com/sripwoud/auberge/pull/128))
- self-host Headscale as Tailscale control server ([#123](https://github.com/sripwoud/auberge/pull/123))

### Fixed

- exclude opt-in vdirsyncer from default backup set
- upsert keys in config set instead of requiring existence ([#127](https://github.com/sripwoud/auberge/pull/127))

## [0.4.4](https://github.com/sripwoud/auberge/compare/v0.4.3...v0.4.4) - 2026-03-10

### Added

- add bichon role for email archiving ([#121](https://github.com/sripwoud/auberge/pull/121))

## [0.4.3](https://github.com/sripwoud/auberge/compare/v0.4.2...v0.4.3) - 2026-03-10

### Added

- add `--skip-tags` flag to `ansible` `run` and `check` subcommands ([#120](https://github.com/sripwoud/auberge/pull/120))
- assign subdomain to `paperless` via Tailscale-only DNS ([#118](https://github.com/sripwoud/auberge/pull/118))

### Other

- update README.md

## [0.4.2](https://github.com/sripwoud/auberge/compare/v0.4.1...v0.4.2) - 2026-03-09

### Added

- add PostgreSQL dump/restore and offsite push via `restic` ([#114](https://github.com/sripwoud/auberge/pull/114))
- auto-deploy infrastructure dependencies when deploying apps ([#113](https://github.com/sripwoud/auberge/pull/113))
- validate required config before ansible execution ([#112](https://github.com/sripwoud/auberge/pull/112))
- *(cli)* add shorthand aliases for all subcommands ([#111](https://github.com/sripwoud/auberge/pull/111))
- configure Tailscale DNS to use Blocky ([#107](https://github.com/sripwoud/auberge/pull/107))

### Other

- extract `SshSession` struct to eliminate SSH arg duplication ([#116](https://github.com/sripwoud/auberge/pull/116))
- remove unused namecheap config and restructure sections ([#109](https://github.com/sripwoud/auberge/pull/109))

## [0.4.1](https://github.com/sripwoud/auberge/compare/v0.4.0...v0.4.1) - 2026-03-08

### Added

- `paperless-ngx` role with tailscale-only access ([#91](https://github.com/sripwoud/auberge/pull/91))

### Fixed

- *(cli)* generate ansible inventory from hosts.toml ([#104](https://github.com/sripwoud/auberge/pull/104))
- *(apt)* remove obsolete golang-1.24 apt pin ([#96](https://github.com/sripwoud/auberge/pull/96))

### Other

- add paperless-ngx to landing page and sort apps table
- *(ansible)* migrate deprecated facts to `ansible_facts` dict ([#98](https://github.com/sripwoud/auberge/pull/98))
- remove env section from mise.toml ([#102](https://github.com/sripwoud/auberge/pull/102))
- *(tailscale)* replace interactive prompt with fail-fast assertion ([#94](https://github.com/sripwoud/auberge/pull/94))

## [0.4.0](https://github.com/sripwoud/auberge/compare/v0.3.13...v0.4.0) - 2026-03-02

### Added

- [**breaking**] unify config to replace env vars ([#88](https://github.com/sripwoud/auberge/pull/88))
- *(colporteur)* add ansible role for newsletter-to-feed service ([#86](https://github.com/sripwoud/auberge/pull/86))

## [0.3.13](https://github.com/sripwoud/auberge/compare/v0.3.12...v0.3.13) - 2026-02-27

### Added

- *(ci)* add sha256 checksums to release binaries

### Fixed

- *(ci)* drop windows target (ansible requires unix control node)
- *(ci)* drop x86_64-pc-windows-msvc target

### Other

- update platform support after dropping windows target

## [0.3.12](https://github.com/sripwoud/auberge/compare/v0.3.11...v0.3.12) - 2026-02-26

### Fixed

- *(ci)* make vendored openssl conditional on non-windows targets

### Other

- update README.md ([#84](https://github.com/sripwoud/auberge/pull/84))

## [0.3.11](https://github.com/sripwoud/auberge/compare/v0.3.10...v0.3.11) - 2026-02-26

### Fixed

- *(ci)* drop x86_64-apple-darwin target (macos intel runners deprecated)

## [0.3.10](https://github.com/sripwoud/auberge/compare/v0.3.9...v0.3.10) - 2026-02-26

### Fixed

- *(ci)* replace deprecated macos-13 runner with macos-15-large

## [0.3.9](https://github.com/sripwoud/auberge/compare/v0.3.8...v0.3.9) - 2026-02-26

### Fixed

- *(ci)* use correct release-plz output field for tag extraction

## [0.3.8](https://github.com/sripwoud/auberge/compare/v0.3.7...v0.3.8) - 2026-02-26

### Fixed

- *(ci)* vendor openssl for aarch64-linux cross-compilation

## [0.3.7](https://github.com/sripwoud/auberge/compare/v0.3.6...v0.3.7) - 2026-02-26

### Fixed

- *(ci)* pass release tag to binary upload action

## [0.3.6](https://github.com/sripwoud/auberge/compare/v0.3.5...v0.3.6) - 2026-02-26

### Fixed

- *(ci)* add cross-toolchain setup for aarch64-linux builds

### Other

- release v0.3.5 ([#76](https://github.com/sripwoud/auberge/pull/76))
- add pre-compiled binary install option ([#75](https://github.com/sripwoud/auberge/pull/75))
- add workflow_dispatch for manual binary builds
- add multi-platform binary releases ([#74](https://github.com/sripwoud/auberge/pull/74))
- add crates.io version badge to README

## [0.3.5](https://github.com/sripwoud/auberge/compare/v0.3.4...v0.3.5) - 2026-02-26

### Fixed

- *(ci)* add cross-toolchain setup for aarch64-linux builds

### Other

- add pre-compiled binary install option ([#75](https://github.com/sripwoud/auberge/pull/75))
- add workflow_dispatch for manual binary builds
- add multi-platform binary releases ([#74](https://github.com/sripwoud/auberge/pull/74))
- add crates.io version badge to README

## [0.3.4](https://github.com/sripwoud/auberge/compare/v0.3.3...v0.3.4) - 2026-02-16

### Added

- *(calendar)* add automatic birthday calendar sync ([#69](https://github.com/sripwoud/auberge/pull/69))

## [0.3.3](https://github.com/sripwoud/auberge/compare/v0.3.2...v0.3.3) - 2026-02-10

### Fixed

- *(freshrss)* enable automatic feed updates via systemd timer ([#66](https://github.com/sripwoud/auberge/pull/66))

## [0.3.2](https://github.com/sripwoud/auberge/compare/v0.3.1...v0.3.2) - 2026-02-09

### Added

- *(ansible)* add syncthing role for file synchronization ([#64](https://github.com/sripwoud/auberge/pull/64))

## [0.3.1](https://github.com/sripwoud/auberge/compare/v0.3.0...v0.3.1) - 2026-02-06

### Added

- *(ansible)* add openclaw deployment role ([#54](https://github.com/sripwoud/auberge/pull/54))

### Fixed

- deploy OpenClaw with dynamic bootstrap user support ([#63](https://github.com/sripwoud/auberge/pull/63))

### Other

- *(deps)* bump time from 0.3.45 to 0.3.47 in the cargo group across 1 directory ([#62](https://github.com/sripwoud/auberge/pull/62))
- *(deps)* bump bytes from 1.11.0 to 1.11.1 in the cargo group across 1 directory ([#53](https://github.com/sripwoud/auberge/pull/53))
- fix release_commits regex

## [0.3.0](https://github.com/sripwoud/auberge/compare/v0.2.0...v0.3.0) - 2026-02-03

### Added

- [**breaking**] replace Radicale with Baikal for CalDAV/CardDAV ([#50](https://github.com/sripwoud/auberge/pull/50))

### Other

- restructure documentation with `docsify` ([#48](https://github.com/sripwoud/auberge/pull/48))
- Create CNAME
- streamline README and link to documentation site

### Added

- **(breaking)** Replace Radicale with Baikal as CalDAV/CardDAV backend
  - New `baikal` Ansible role (PHP-FPM, Caddy, SQLite)
  - Playbook `remove-radicale.yml` for migration with optional backup
  - CLI backup/restore and DNS use `baikal` app; env: `BAIKAL_ADMIN_PASSWORD`, `BAIKAL_SUBDOMAIN`

## [0.2.0](https://github.com/sripwoud/auberge/compare/v0.1.4...v0.2.0) - 2026-01-26

### Added

- [**breaking**] reorganize backup structure to timestamp-first ([#45](https://github.com/sripwoud/auberge/pull/45))

### Other

- harden workflow permissions ([#46](https://github.com/sripwoud/auberge/pull/46))

## [0.1.4](https://github.com/sripwoud/auberge/compare/v0.1.3...v0.1.4) - 2026-01-26

### Added

- *(yourls)* automated deployment with database initialization ([#44](https://github.com/sripwoud/auberge/pull/44))
- improve CLI output ([#42](https://github.com/sripwoud/auberge/pull/42))

### Other

- Add --force/-f flag to skip confirmation prompts for CI/CD automation ([#39](https://github.com/sripwoud/auberge/pull/39))

## [0.1.3](https://github.com/sripwoud/auberge/compare/v0.1.2...v0.1.3) - 2026-01-25

### Added

- add port 853 warning for blocky DNS over TLS ([#38](https://github.com/sripwoud/auberge/pull/38))
- add cross-host restore for VPS migration ([#29](https://github.com/sripwoud/auberge/pull/29))

### Fixed

- replace namecheap warnings with cloudflare instructions ([#35](https://github.com/sripwoud/auberge/pull/35))

### Other

- add retry logic for ansible-galaxy install ([#36](https://github.com/sripwoud/auberge/pull/36))
- use `cargo-nextest` for tests ([#28](https://github.com/sripwoud/auberge/pull/28))

### Added

- *(backup)* cross-host restore with `--from-host` flag for VPS migration and disaster recovery
  - Pre-flight validation (SSH connectivity, service existence, disk space)
  - Hostname confirmation prompt to prevent accidental cross-host restores
  - Automatic emergency backup of target host before overwrite
  - Post-restore guidance for manual steps (DNS, config regeneration, health checks)

## [0.1.2](https://github.com/sripwoud/auberge/compare/v0.1.1...v0.1.2) - 2026-01-23

### Added

- *(ssh)* add key authorization command ([#27](https://github.com/sripwoud/auberge/pull/27))
- add backup and restore commands for application data ([#25](https://github.com/sripwoud/auberge/pull/25))

### Other

- *(ssh)* document interactive fallback and SSH config import

## [0.1.1](https://github.com/sripwoud/auberge/compare/v0.1.0...v0.1.1) - 2026-01-22

### Added

- *(ansible)* integrate xdg hosts and playbooks with ansible commands
- *(hosts)* add host management with xdg config storage
- xdg base directory and hybrid distribution architecture ([#23](https://github.com/sripwoud/auberge/pull/23))

### Other

- add host management to readme quick start
- add host management section to develop.md
- *(release)* configure release-plz to only release on feat and fix commits
- align config documentation with mise.toml refactor
- *(readme)* update setup instructions for Cloudflare API token

## [0.1.0](https://github.com/sripwoud/auberge/releases/tag/v0.1.0) - 2026-01-22

### Added

- *(ci)* add release-plz workflow for automated releases ([#19](https://github.com/sripwoud/auberge/pull/19))
- migrate DNS provider from Namecheap to Cloudflare ([#17](https://github.com/sripwoud/auberge/pull/17))
- *(dns)* [**breaking**] implement sandbox-by-default with production flag
- *(dns)* add rate limiting to batch DNS operations
- *(dns)* add logging for deserialization failures
- *(apt)* remove apache2 web server to prevent port conflicts
- add short aliases for all commands and subcommands
- *(dns)* add set-all command for batch subdomain creation
- make app subdomains configurable via environment variables
- add namecheap ip whitelisting warning for ssl certificates
- use minijinja to evaluate Jinja2 templates in inventory
- make deployment fully declarative with port handling
- *(bootstrap)* set hostname from inventory name
- add provider firewall warnings for bootstrap
- *(bootstrap)* atomic SSH port + firewall transition pattern
- *(bootstrap)* auto-prompt for password on first connection
- use SSH_PORT env var for secure port configuration
- refactor playbooks into layered architecture with hierarchical tagging ([#12](https://github.com/sripwoud/auberge/pull/12))
- *(dns)* add namecheap DNS management commands ([#8](https://github.com/sripwoud/auberge/pull/8))
- *(cli)* add rust CLI for selfhost management
- *(ssh)* add connection validation to prevent lockouts during port changes
- *(ansible)* implement dual-user security model and improve infrastructure
- *(ansible)* add Navidrome music server role
- *(ansible)* configure freshrss with automatic feed updates
- *(ansible)* add freshrss role for rss feed aggregator
- *(radicale)* add birthday calendar and git versioning
- override remote user in inventory
- add vibecoder playbook ([#2](https://github.com/sripwoud/auberge/pull/2))
- add yourls role
- add wireguard role
- renew blocky lets encrypt certificate
- define blocky role
- deploy calibre with ansible
- deploy webdav server with ansible
- deploy radicale with ansible
- deploy caddy
- *(ansible)* define init playbook to setup VPS
- remove nginx configs
- *(yourls)* convert from nginx to caddy
- *(calibre)* convert from nginx to caddy
- *(radicale)* convert from nginx to caddy
- add adguard home config files
- add wireguard script
- add minflux fly.toml and deply script
- add `radicale` nginx and service config files
- add calibre server nginx and service files

### Fixed

- *(caddy)* use 127.0.0.1 instead of localhost for reverse proxy
- *(dns)* remove double-fetch bug in set_a_record
- add radicale and webdav password variables to group_vars
- *(radicale)* use admin_user_name instead of undefined user_name
- *(navidrome)* add admin user to navidrome group for sync access
- *(navidrome)* let deb package create user and group
- *(navidrome)* create music folder after user creation
- standardize app subdomains to use primary_domain variable
- *(blocky)* add missing reload systemd handler
- *(caddy)* update apt cache after adding xcaddy repository
- *(caddy)* replace deprecated apt_key with get_url for GPG key
- *(infrastructure)* pass user variables to bash role
- *(inventory)* add IdentitiesOnly=yes to prevent too many auth failures
- *(inventory)* accept ansible_port as string or u16 for flexible parsing
- *(apt)* use modern repository management without apt-key
- *(ssh)* validate with ansible user key and define ssh_port globally
- *(bootstrap)* ignore known_hosts during initial password connection
- *(bootstrap)* disable strict host checking for initial password connection
- *(ssh)* remove keyname prompt and use consistent key path pattern
- *(user)* use ADMIN_USER_NAME env var instead of prompting
- *(ansible_user)* create sshusers group before adding users to it
- run ansible-playbook from ansible/ dir to find ansible.cfg
- disable vault password prompt since using mise secrets
- *(navidrome)* proper music upload permissions
- *(ansible)* add SSH key path for lechuck-cloud connection
- *(freshrss)* add PHP sessions directory to ReadWritePaths
- *(freshrss)* handle local modifications in git repository
- *(caddy)* create log directory with proper permissions
- *(blocky)* fix lego renewal script issues
- *(blocky)* set proper ownership for lego binary
- update vibecoder playbook
- update roles path

### Other

- update mise tasks
- *(deps)* update namecheap to fix IsSuccess validation
- *(deps)* update namecheap to fix boolean deserialization
- remove unused code to eliminate warnings
- add NAMECHEAP_CLIENT_IP secret
- *(deps)* update namecheap fork to latest commit
- *(deps)* switch to namecheap fork with API error visibility fix
- *(sync)* use ansible user instead of admin for music sync
- *(dns)* dynamically discover subdomains from env vars
- remove unused email field from UserConfig
- add mise tasks for building and running auberge CLI
- simplify inventory and rename hosts to auberge
- streamline local dev config to single source of truth ([#14](https://github.com/sripwoud/auberge/pull/14))
- mv mise config to root
- update hk config
- parameterize user config for public repository ([#11](https://github.com/sripwoud/auberge/pull/11))
- rename main to master
- rename to `auberge` and reorganize as CLI-first structure ([#10](https://github.com/sripwoud/auberge/pull/10))
- lint ([#9](https://github.com/sripwoud/auberge/pull/9))
- remove mise ansible tasks
- format ssh validation yaml
- format and add wireguard to selfhosted playbook
- *(navidrome)* use .deb package instead of manual binary
- add .claude to gitignore
- migrate mise config from .config/mise to .mise
- edit vibecoder debug exit message
- lint
- wip
- add convco to mise tools
- restructure repo ([#3](https://github.com/sripwoud/auberge/pull/3))
- setup hk and gh actions ([#1](https://github.com/sripwoud/auberge/pull/1))
- remove unused
- define ansible roles
- reduce miniflux machine memory
- update miniflux deploy task
