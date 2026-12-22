# Changelog

## [3.0.0](https://github.com/mulhamna/portbar/compare/v4.0.0...v3.0.0) (2026-12-22)


### ⚠ BREAKING CHANGES

* PortBar replaces the Swift and Xcode build with Rust and Tauri. The installer requires SHA256SUMS and installs Linux binaries in the user bin directory instead of fetching a DEB.

### Features

* add a right-click menu to the status bar icon ([b9891ae](https://github.com/mulhamna/portbar/commit/b9891aed3b0f5e63bc23e622049c70c4190fcd92))
* add cpu, memory and pid columns to the port list ([965d0c5](https://github.com/mulhamna/portbar/commit/965d0c5ae9df9f2fd6723507383d720c0bffc60a))
* add curl install script ([4fdb197](https://github.com/mulhamna/portbar/commit/4fdb197a612de3e76456ad72d53cd0b5d5ebd911))
* add lightning-bolt app icon ([15eb90e](https://github.com/mulhamna/portbar/commit/15eb90e41438459a9260f4eb3c52702055afb724))
* add port search and related-port grouping ([724f4b6](https://github.com/mulhamna/portbar/commit/724f4b6e075a89b924166769fe16456932772d60))
* add port search and related-port grouping to popover ([f32d3a7](https://github.com/mulhamna/portbar/commit/f32d3a7e9e9a596de1bcf1d5e79b51f822240209))
* **cli:** add standalone port listing, watch and guarded stop ([e58867d](https://github.com/mulhamna/portbar/commit/e58867d33189029cfe3c7fdf4b6f9e0797de083f))
* **core:** scan local TCP listeners and container mappings in Rust ([3434f68](https://github.com/mulhamna/portbar/commit/3434f68e89aae15ee1d7b2d5dbc8ca8cb7ab827d))
* **core:** scan Windows TCP listeners and guard process ownership ([5dc7957](https://github.com/mulhamna/portbar/commit/5dc7957e8a509b2120784d8d2119d8b0416f3061))
* **desktop:** add the Tauri tray app and configurable port table ([c9fdbe9](https://github.com/mulhamna/portbar/commit/c9fdbe9557de44278233b69bb1adae6f14a4df28))
* **desktop:** support the Windows tray and window lifecycle ([ae76aed](https://github.com/mulhamna/portbar/commit/ae76aed86877ec98baa03215f0220460a927f59a))
* detect LAN bind-scope and harden port scanner ([f95f2d5](https://github.com/mulhamna/portbar/commit/f95f2d513511307a50700ce203460ff3c9e5a41a))
* exposed-port badge, resizable popover, and reliable kill ([d27a276](https://github.com/mulhamna/portbar/commit/d27a276e98dad2b8f21c2f9a7c261049c02f97ee))
* install verified desktop and CLI packages on three platforms ([0d4e9a3](https://github.com/mulhamna/portbar/commit/0d4e9a37d73e8da248d693bccb1be82a1a456e7e))
* let users compose the port row layout ([69b56cb](https://github.com/mulhamna/portbar/commit/69b56cb6314a472cf6598ca7b707d7af60a2c3bc))
* petir-only menu bar with opt-in count and new-port notifications ([2f4dc87](https://github.com/mulhamna/portbar/commit/2f4dc87f84cdbbac97b163817c442aaf6de28193))
* PortBar 3.0 — LAN-exposure marker, reliable kill, resizable popover ([5ff9902](https://github.com/mulhamna/portbar/commit/5ff9902ceda52d2878bb2f98e5e8d23e6c4ab88d))
* sample cpu and memory per listening process ([119efea](https://github.com/mulhamna/portbar/commit/119efea0276b94715acbace2b753f77c8a8e4eaf))
* upgrade and relaunch from the settings window ([b6198e9](https://github.com/mulhamna/portbar/commit/b6198e9dced45b7913b7ad277f643fa8b299b9f9))
* warn about related ports before killing a process ([dd103ce](https://github.com/mulhamna/portbar/commit/dd103ce54d8a9931006218401896015f88b2ae5f))


### Bug Fixes

* align the column header with its rows and give the editor room ([9b4a7e9](https://github.com/mulhamna/portbar/commit/9b4a7e953481e92adc638ff1ef55e172033026b7))
* clamp popover width to screen so it doesn't clip near right edge ([f05fea8](https://github.com/mulhamna/portbar/commit/f05fea8c531974c9438ed3dc74b13a5fe54d3b22))
* clamp popover width to screen so it doesn't clip near right edge ([fd3f6e9](https://github.com/mulhamna/portbar/commit/fd3f6e9a1e0770e66113e9a43f69f40ae0a90357))
* create mount point before attaching DMG in installer ([f672034](https://github.com/mulhamna/portbar/commit/f6720349cf88e060d27054ea41efe6571aaa5168))
* dismiss popover when focus leaves the app ([9ed5a51](https://github.com/mulhamna/portbar/commit/9ed5a5177dd7464d6f38adb6fd1b7c2365a536fd))
* give every column its own gutter so neighbours stop touching ([5453c65](https://github.com/mulhamna/portbar/commit/5453c65f3e126f81f037e9e2e88f84b42cd62d01))
* give the popover the whole screen, not the icon's share ([98a98e2](https://github.com/mulhamna/portbar/commit/98a98e20ab0742e0f53df830e0bb8886354bf73c))
* keep popover wide enough and free the kill button ([e3eec9e](https://github.com/mulhamna/portbar/commit/e3eec9e0a2d3db1b48b2b98d689336e4214c3647))
* keep the popover on screen and size metric bars to their column ([4047a83](https://github.com/mulhamna/portbar/commit/4047a831597435faa653b3c9f33f459c5723070d))
* never render the popover narrower than its columns need ([c521fa0](https://github.com/mulhamna/portbar/commit/c521fa0df77f3760bbaeefbf114ad6fcc4d7143d))
* pin the settings panel height so the editor gets its space ([98f4b08](https://github.com/mulhamna/portbar/commit/98f4b089239d1557350637ccb083d7115174c3ac))
* pop the right-click menu up directly ([9cfa588](https://github.com/mulhamna/portbar/commit/9cfa5883f8e20ac411b24c8f5a499b370c53fa14))
* popover minimum width and kill-button clipping ([2836ace](https://github.com/mulhamna/portbar/commit/2836ace07fb1e76e98300e50e51a5b6881aa3d04))
* prevent installer crash and Gatekeeper block on curl install ([10089d3](https://github.com/mulhamna/portbar/commit/10089d3ecd95e8cbc2be1802592f0c319756cd10))
* prevent installer crash and Gatekeeper block on curl install ([d9d8660](https://github.com/mulhamna/portbar/commit/d9d86600bb39f1d0154c80eab1479f3cefe43d14))
* render versions with all three semver components ([4cd6777](https://github.com/mulhamna/portbar/commit/4cd67772eb6e7d6a51f1b5578f0d9cecbf0d8ebe))
* size popover to fit around the status icon so it never clips ([36423e6](https://github.com/mulhamna/portbar/commit/36423e660797ff9d9623bb8370b5a25f3145aa6a))
* size the settings panel to its content instead of a constant ([0442dd6](https://github.com/mulhamna/portbar/commit/0442dd6c5b6dbe54c20dbab4f62705df30918946))
* size the settings window to what its content measures ([c4ff9ce](https://github.com/mulhamna/portbar/commit/c4ff9ce9eca1e4c0292ab873c70d9baca24ca0f1))
* stabilize PortEntry id to stop watch-list flicker ([a82f360](https://github.com/mulhamna/portbar/commit/a82f360cf09b8e733bd748563d04fe3782371eea))
* stabilize PortEntry id to stop watch-list flicker ([296a9f8](https://github.com/mulhamna/portbar/commit/296a9f80e38ccc2554dac4c097cf1a0119b4251e))
* stop the settings window opening a thousand points wide ([ff1ead0](https://github.com/mulhamna/portbar/commit/ff1ead0408f6908d7c3450c2f8cab3c38a7587c4))


### Miscellaneous Chores

* release 3.0.0 ([de02a73](https://github.com/mulhamna/portbar/commit/de02a730084c17a59507d27e74bbebe6b004e53a))

## [4.0.0](https://github.com/mulhamna/portbar/compare/v3.4.0...v4.0.0) (2026-12-21)


### ⚠ BREAKING CHANGES

* PortBar replaces the Swift and Xcode build with Rust and Tauri. The installer requires SHA256SUMS and installs Linux binaries in the user bin directory instead of fetching a DEB.

### Features

* **cli:** add standalone port listing, watch and guarded stop ([e58867d](https://github.com/mulhamna/portbar/commit/e58867d33189029cfe3c7fdf4b6f9e0797de083f))
* **core:** scan local TCP listeners and container mappings in Rust ([3434f68](https://github.com/mulhamna/portbar/commit/3434f68e89aae15ee1d7b2d5dbc8ca8cb7ab827d))
* **core:** scan Windows TCP listeners and guard process ownership ([5dc7957](https://github.com/mulhamna/portbar/commit/5dc7957e8a509b2120784d8d2119d8b0416f3061))
* **desktop:** add the Tauri tray app and configurable port table ([c9fdbe9](https://github.com/mulhamna/portbar/commit/c9fdbe9557de44278233b69bb1adae6f14a4df28))
* **desktop:** support the Windows tray and window lifecycle ([ae76aed](https://github.com/mulhamna/portbar/commit/ae76aed86877ec98baa03215f0220460a927f59a))
* install verified desktop and CLI packages on three platforms ([0d4e9a3](https://github.com/mulhamna/portbar/commit/0d4e9a37d73e8da248d693bccb1be82a1a456e7e))

## [3.4.0](https://github.com/mulhamna/portbar/compare/v3.3.0...v3.4.0) (2026-08-21)


### Features

* add a right-click menu to the status bar icon ([b9891ae](https://github.com/mulhamna/portbar/commit/b9891aed3b0f5e63bc23e622049c70c4190fcd92))


### Bug Fixes

* give the popover the whole screen, not the icon's share ([98a98e2](https://github.com/mulhamna/portbar/commit/98a98e20ab0742e0f53df830e0bb8886354bf73c))
* pop the right-click menu up directly ([9cfa588](https://github.com/mulhamna/portbar/commit/9cfa5883f8e20ac411b24c8f5a499b370c53fa14))

## [3.3.0](https://github.com/mulhamna/portbar/compare/v3.2.0...v3.3.0) (2026-08-17)


### Features

* add cpu, memory and pid columns to the port list ([965d0c5](https://github.com/mulhamna/portbar/commit/965d0c5ae9df9f2fd6723507383d720c0bffc60a))
* let users compose the port row layout ([69b56cb](https://github.com/mulhamna/portbar/commit/69b56cb6314a472cf6598ca7b707d7af60a2c3bc))
* sample cpu and memory per listening process ([119efea](https://github.com/mulhamna/portbar/commit/119efea0276b94715acbace2b753f77c8a8e4eaf))
* upgrade and relaunch from the settings window ([b6198e9](https://github.com/mulhamna/portbar/commit/b6198e9dced45b7913b7ad277f643fa8b299b9f9))


### Bug Fixes

* align the column header with its rows and give the editor room ([9b4a7e9](https://github.com/mulhamna/portbar/commit/9b4a7e953481e92adc638ff1ef55e172033026b7))
* give every column its own gutter so neighbours stop touching ([5453c65](https://github.com/mulhamna/portbar/commit/5453c65f3e126f81f037e9e2e88f84b42cd62d01))
* keep the popover on screen and size metric bars to their column ([4047a83](https://github.com/mulhamna/portbar/commit/4047a831597435faa653b3c9f33f459c5723070d))
* never render the popover narrower than its columns need ([c521fa0](https://github.com/mulhamna/portbar/commit/c521fa0df77f3760bbaeefbf114ad6fcc4d7143d))
* pin the settings panel height so the editor gets its space ([98f4b08](https://github.com/mulhamna/portbar/commit/98f4b089239d1557350637ccb083d7115174c3ac))
* render versions with all three semver components ([4cd6777](https://github.com/mulhamna/portbar/commit/4cd67772eb6e7d6a51f1b5578f0d9cecbf0d8ebe))
* size the settings panel to its content instead of a constant ([0442dd6](https://github.com/mulhamna/portbar/commit/0442dd6c5b6dbe54c20dbab4f62705df30918946))
* size the settings window to what its content measures ([c4ff9ce](https://github.com/mulhamna/portbar/commit/c4ff9ce9eca1e4c0292ab873c70d9baca24ca0f1))
* stop the settings window opening a thousand points wide ([ff1ead0](https://github.com/mulhamna/portbar/commit/ff1ead0408f6908d7c3450c2f8cab3c38a7587c4))

## [3.2.0](https://github.com/mulhamna/portbar/compare/v3.1.4...v3.2.0) (2026-08-11)


### Features

* add port search and related-port grouping ([724f4b6](https://github.com/mulhamna/portbar/commit/724f4b6e075a89b924166769fe16456932772d60))
* add port search and related-port grouping to popover ([f32d3a7](https://github.com/mulhamna/portbar/commit/f32d3a7e9e9a596de1bcf1d5e79b51f822240209))
* warn about related ports before killing a process ([dd103ce](https://github.com/mulhamna/portbar/commit/dd103ce54d8a9931006218401896015f88b2ae5f))

## [3.1.4](https://github.com/mulhamna/portbar/compare/v3.1.3...v3.1.4) (2026-08-06)


### Bug Fixes

* prevent installer crash and Gatekeeper block on curl install ([10089d3](https://github.com/mulhamna/portbar/commit/10089d3ecd95e8cbc2be1802592f0c319756cd10))
* prevent installer crash and Gatekeeper block on curl install ([d9d8660](https://github.com/mulhamna/portbar/commit/d9d86600bb39f1d0154c80eab1479f3cefe43d14))

## [3.1.3](https://github.com/mulhamna/portbar/compare/v3.1.2...v3.1.3) (2026-07-24)


### Bug Fixes

* stabilize PortEntry id to stop watch-list flicker ([a82f360](https://github.com/mulhamna/portbar/commit/a82f360cf09b8e733bd748563d04fe3782371eea))
* stabilize PortEntry id to stop watch-list flicker ([296a9f8](https://github.com/mulhamna/portbar/commit/296a9f80e38ccc2554dac4c097cf1a0119b4251e))

## [3.1.2](https://github.com/mulhamna/portbar/compare/v3.1.1...v3.1.2) (2026-07-12)


### Bug Fixes

* size popover to fit around the status icon so it never clips ([36423e6](https://github.com/mulhamna/portbar/commit/36423e660797ff9d9623bb8370b5a25f3145aa6a))

## [3.1.1](https://github.com/mulhamna/portbar/compare/v3.1.0...v3.1.1) (2026-07-12)


### Bug Fixes

* clamp popover width to screen so it doesn't clip near right edge ([f05fea8](https://github.com/mulhamna/portbar/commit/f05fea8c531974c9438ed3dc74b13a5fe54d3b22))
* clamp popover width to screen so it doesn't clip near right edge ([fd3f6e9](https://github.com/mulhamna/portbar/commit/fd3f6e9a1e0770e66113e9a43f69f40ae0a90357))

## [3.1.0](https://github.com/mulhamna/portbar/compare/v3.0.0...v3.1.0) (2026-07-12)


### Features

* petir-only menu bar with opt-in count and new-port notifications ([2f4dc87](https://github.com/mulhamna/portbar/commit/2f4dc87f84cdbbac97b163817c442aaf6de28193))

## [3.0.0](https://github.com/mulhamna/portbar/compare/v2.1.0...v3.0.0) (2026-07-08)


### Features

* add curl install script ([4fdb197](https://github.com/mulhamna/portbar/commit/4fdb197a612de3e76456ad72d53cd0b5d5ebd911))
* add lightning-bolt app icon ([15eb90e](https://github.com/mulhamna/portbar/commit/15eb90e41438459a9260f4eb3c52702055afb724))
* detect LAN bind-scope and harden port scanner ([f95f2d5](https://github.com/mulhamna/portbar/commit/f95f2d513511307a50700ce203460ff3c9e5a41a))
* exposed-port badge, resizable popover, and reliable kill ([d27a276](https://github.com/mulhamna/portbar/commit/d27a276e98dad2b8f21c2f9a7c261049c02f97ee))
* PortBar 3.0 — LAN-exposure marker, reliable kill, resizable popover ([5ff9902](https://github.com/mulhamna/portbar/commit/5ff9902ceda52d2878bb2f98e5e8d23e6c4ab88d))


### Bug Fixes

* create mount point before attaching DMG in installer ([f672034](https://github.com/mulhamna/portbar/commit/f6720349cf88e060d27054ea41efe6571aaa5168))
* dismiss popover when focus leaves the app ([9ed5a51](https://github.com/mulhamna/portbar/commit/9ed5a5177dd7464d6f38adb6fd1b7c2365a536fd))
* keep popover wide enough and free the kill button ([e3eec9e](https://github.com/mulhamna/portbar/commit/e3eec9e0a2d3db1b48b2b98d689336e4214c3647))
* popover minimum width and kill-button clipping ([2836ace](https://github.com/mulhamna/portbar/commit/2836ace07fb1e76e98300e50e51a5b6881aa3d04))


### Miscellaneous Chores

* release 3.0.0 ([de02a73](https://github.com/mulhamna/portbar/commit/de02a730084c17a59507d27e74bbebe6b004e53a))
