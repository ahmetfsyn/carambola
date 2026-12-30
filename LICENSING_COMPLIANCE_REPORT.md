# Carambola — Licensing Compliance Report

- **Date:** 2026-12-30
- **Repository:** `E:\Projects\carambola`
- **Branch:** `feat/annotation-ux-mouse-interactions`
- **HEAD:** `cfd8a4c` (`fix(ci): guard native release jobs to version tags`)
- **Scope:** Licenses, third-party notices, Slint attribution, contribution terms,
  public documentation, and release packaging.
- **Operational limits:** No commit, staging, push, merge, tag, or release was
  performed. Historical Git commit authorship was not changed. This report is a
  compliance-engineering record, not legal advice.

**Working-tree note:** the working tree already contained unrelated staged
changes before this task started (including feature edits, `TODO.md`, and
untracked/staged audit documents). Those changes were left in place. This task
only added or edited licensing, attribution, documentation, UI About-dialog, and
release-packaging files.

## 1. Final licensing model

Carambola's original project code and materials are distributed under the
**PolyForm Noncommercial License 1.0.0**.

Carambola is source-available software, not OSI-approved open-source software.
The official license text governs all permitted and restricted uses. In
particular, the license permits personal, educational, research, and other
noncommercial uses permitted by its text, including permitted changes and
personal forks. It does not grant unrestricted commercial exploitation rights.
Commercial use requires separate written permission from the copyright holder.
Separate commercial licensing may be available from the copyright holder.

Third-party components remain under their own licenses. The PolyForm license
does not replace or alter third-party license terms.

## 2. Copyright and ownership statement

Public copyright notice:

`Copyright (c) 2026 Ahmet Sayan`

- The owner's personal Git alias is intentionally not used in public licensing
  materials.
- Historical Git commit authorship was not rewritten.
- No other human contributor ownership is represented.
- External contributions retain contributor copyright. `CONTRIBUTING.md` uses a
  license grant, not a copyright assignment, so accepted contributions can be
  distributed under the project license and can be covered by separate
  commercial licenses.

## 3. Main license verification

- The official PolyForm Noncommercial 1.0.0 text was obtained from
  `https://polyformproject.org/licenses/noncommercial/1.0.0`.
- The official text file's SHA-256 was recorded during verification as
  `ffcca38841adb694b6f380647e15f17c446a4d1656fed51a1e2041d064c94cc8`.
- Root `LICENSE` contains the copyright notice, `Required Notice:` line, and the
  complete official license body.
- A comparison of the body after the project notice against the downloaded
  official text returned an exact match.
- The SPDX identifier was verified at
  `https://spdx.org/licenses/PolyForm-Noncommercial-1.0.0.html` as
  `PolyForm-Noncommercial-1.0.0`.
- `native-app/Cargo.toml` now declares:
  - `authors = ["Ahmet Sayan"]`
  - `license = "PolyForm-Noncommercial-1.0.0"`
- `cargo metadata --locked --format-version 1 --no-deps` reports the package
  license as `PolyForm-Noncommercial-1.0.0`.
- Contradictory statements that no project license existed were removed from the
  public README, website, and current release notes. Historical v1.1.0 notes
  retain their historical context while pointing to the current license.

## 4. Dependency audit results

### Method

- `cargo metadata --locked --format-version 1` was used for the complete
  all-target Cargo graph.
- `cargo-about` 0.9.3 was installed externally and run with
  `native-app/about.toml` and `native-app/about.hbs`.
- The release graph was filtered to `x86_64-pc-windows-msvc`; the full metadata
  graph was also audited for other target-only packages.
- `about.toml` records accepted licenses, ignores the private root crate, and
  contains checksum-pinned clarifications for the Slint crates.
- `THIRD-PARTY-NOTICES` was generated from the Windows release dependency graph
  and augmented in the template with the preserved Slint license text and
  website runtime-font/component notices.

### Results

- **Full Cargo metadata graph:** 587 packages including the root package; 586
  third-party packages.
- **Windows release graph:** 282 third-party packages.
- **Other target-only packages:** 304 packages (macOS/Linux/Android/Web-related
  target dependencies not built into the Windows release).
- **Website npm graph:** 123 packages in `website/package-lock.json`.
- **Incompatible licenses found:** none in the Windows release graph or the
  audited all-target graph.
- **Windows license families:** MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause,
  BSL-1.0, CC0-1.0, ISC, Unicode-3.0, Zlib, and Slint Royalty-Free 2.0 (selected
  for Slint crates).
- **Website license families:** MIT, Apache-2.0, BSD-3-Clause, ISC, and
  CC-BY-4.0 (`caniuse-lite`, build-time only).
- **Direct Windows dependencies:** `env_logger`, `image`, `log`, `serde`,
  `serde_json`, `slint`, `slint-build`, `cc`, `embed-resource`,
  `raw-window-handle`, and `windows`.
- **Other direct target dependencies:** `arboard` (macOS/Linux; transitive on
  Windows), `objc2`, and `objc2-app-kit`.
- **No attribution required by selected license:** only packages whose selected
  license is `Unlicense` or `CC0-1.0`; such packages are still retained in
  `THIRD-PARTY-NOTICES` for transparency.
- **LGPL alternatives:** packages with an `LGPL-2.1-or-later` option (for
  example `r-efi` and related entries) are used under the MIT/Apache option, not
  the LGPL option.

`cargo-about` emitted warnings for the custom
`LicenseRef-Slint-Royalty-free-2.0` license file because it did not harvest the
crate's `LICENSES/` directory automatically. The full official Slint license
text was verified separately and is reproduced in `THIRD-PARTY-NOTICES`; this is
a tool-harvesting warning, not an unresolved license conflict.

## 5. Slint licensing and attribution verification

- Carambola depends on `slint` and `slint-build` 1.18.1.
- The selected license is the **Slint Royalty-Free Desktop, Mobile, and Web
  Applications License 2.0**, not GPL-3.0-only and not the commercial Software
  license.
- The official license text is preserved at
  `LICENSES/Slint-Royalty-Free-2.0.md` with SHA-256
  `5167f5056e850419106ab6265efbdca7cba4d99c849d1445ca0bbf6a1e2315fe`, matching
  the SHA-256 published by Slint.
- The application imports `AboutSlint` in `native-app/ui/overlay.slint` and
  displays it in the new `AboutPrototype` dialog.
- The tray menu (`native-app/src/platform/tray.rs`) now includes
  **About Carambola**, and `native-app/src/main.rs` opens the dialog from that
  top-level tray menu.
- The website's download section displays the official
  `MadeWithSlint-logo-whitebg.png` attribution badge, copied from the Slint
  repository and linked to `https://slint.dev/`.
- The website production build includes the badge asset.
- Slint is integrated into a desktop application; the application does not
  distribute Slint alone and does not expose Slint's APIs as its own public API.
- The software renderer selected by the application is a Slint component; the
  Slint crate's triple-license choice is satisfied by electing the Royalty-Free
  2.0 option.

## 6. Asset licensing results

- `native-app/assets/carambola.ico` and
  `website/public/assets/carambola-icon.png` have no separate third-party
  license or attribution metadata in the repository. They are treated as
  original Carambola project assets. **Assumption:** confirm provenance if either
  icon was externally sourced.
- `native-app/ui/icons/*.svg` are simple project UI icons with no third-party
  license metadata. Treated as original project assets; same provenance
  assumption applies.
- `website/public/assets/MadeWithSlint-logo-whitebg.png` is the official Slint
  attribution badge used for Slint Royalty-Free 2.0 compliance.
- Website fonts **DM Sans** and **Manrope** are loaded from Google Fonts, not
  bundled into the repository or desktop release. Their upstream font
  repositories identify them as licensed under the SIL Open Font License 1.1.
- Website runtime React and React DOM notices are included in
  `THIRD-PARTY-NOTICES`; other website dependencies are documented in
  `website/package-lock.json`.
- `website/package-lock.json` uses package metadata for 123 locked packages; the
  only CC-BY-4.0 package identified is the build-time `caniuse-lite` dependency.

## 7. Third-party notice coverage

- Root `THIRD-PARTY-NOTICES` exists and is generated from the Windows dependency
  graph.
- It contains:
  - the Slint Royalty-Free 2.0 attribution section and full official license
    text;
  - the package/version/license list for the 282-package Windows release graph;
  - harvested license texts and notices for Rust dependencies;
  - React/React DOM MIT notices for the website runtime;
  - a note about website fonts and build-only dependencies.
- The portable release ZIP includes `LICENSE` and `THIRD-PARTY-NOTICES`.
- The release workflow now uploads `LICENSE` and `THIRD-PARTY-NOTICES` as
  separate release assets and includes them in `SHA256SUMS.txt`.
- Existing third-party license files, including `native-app/vendor/winit-0.30.13/LICENSE`,
  were not removed or modified.

## 8. Contribution policy implementation

- `CONTRIBUTING.md` documents:
  - welcome bug reports, feature suggestions, patches, performance improvements,
    and features;
  - contributor responsibility to have the right to submit;
  - contributor retention of copyright;
  - no automatic copyright transfer from opening a PR;
  - distribution under PolyForm Noncommercial 1.0.0;
  - a non-exclusive, royalty-free, irrevocable license grant to Ahmet Sayan for
    use, modification, distribution, sublicensing, and commercial licensing of
    accepted contributions;
  - exclusion of incompatible third-party material;
  - maintainer discretion to accept or reject.
- The license grant is not a copyright assignment. It is included because a
  PolyForm noncommercial project cannot offer separate commercial licenses for
  contributor-owned code without sufficient rights from the contributor.
- `.github/pull_request_template.md` adds an explicit acknowledgement checkbox
  for the contribution terms and rights confirmation.
- The policy does not claim that opening a PR alone transfers ownership.

## 9. Files created, modified, or removed

**Created**

- `LICENSE`
- `LICENSES/Slint-Royalty-Free-2.0.md`
- `THIRD-PARTY-NOTICES`
- `CONTRIBUTING.md`
- `.github/pull_request_template.md`
- `LICENSING_COMPLIANCE_REPORT.md`
- `native-app/about.toml`
- `native-app/about.hbs`
- `website/public/assets/MadeWithSlint-logo-whitebg.png`

**Modified**

- `native-app/Cargo.toml`
- `native-app/ui/overlay.slint`
- `native-app/src/main.rs`
- `native-app/src/core/lifecycle.rs`
- `native-app/src/platform/tray.rs`
- `README.md`
- `native-app/README.md`
- `RELEASE_NOTES.md`
- `native-app/RELEASE_NOTES_v1.1.0.md`
- `website/src/App.tsx`
- `website/src/styles.css`
- `PROJECT_STRUCTURE.md`
- `.github/workflows/release-native.yml`

**Removed**

- None.

No `LICENSE` or third-party license file was deleted.

## 10. Tests and commands executed

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **Passed**; no output. |
| `cargo test --locked --all-targets` | **Passed**; 146 tests passed, 0 failed. One pre-existing dead-code warning in `selection.rs`. |
| `cargo clippy --locked --all-targets` | **Passed** (exit 0); existing warnings remain (34 binary warnings, 40 test warnings). No Clippy errors. |
| `cargo build --locked --release` | **Passed**; release executable built. 12 pre-existing dead-code warnings. |
| `./tools/Test-ReleaseMetadata.ps1` | **Passed**. |
| `./tools/Validate-ReleaseMetadata.ps1 -Tag v1.1.1 -SkipGit` | **Passed**; validated tag/version and executable target. |
| `npm run build` (`website/`) | **Passed**; `tsc --noEmit` and Vite build succeeded; 27 modules transformed. |
| `cargo about generate --locked --offline about.hbs -o ..\THIRD-PARTY-NOTICES` | **Exit 0**; generated notices. Emitted 11 warnings about automatically harvesting the custom Slint license file; Slint text included and hash-verified manually. |
| `cargo metadata --locked --format-version 1 --no-deps` | Confirmed `license=PolyForm-Noncommercial-1.0.0` and author `Ahmet Sayan`. |
| Root `LICENSE` body comparison | Exact match against official PolyForm text body. |
| `LICENSES/Slint-Royalty-Free-2.0.md` SHA-256 | Matches official Slint-published SHA-256. |
| Portable ZIP packaging simulation | ZIP contains `carambola-native.exe`, `LICENSE`, `THIRD-PARTY-NOTICES`, and `README.txt`. |

`cargo-deny` was not installed in the environment; `cargo-about` was used for
the dependency license audit.

## 11. Remaining risks and unresolved questions

1. **Installer packaging is not present in this branch.** The installer files
   exist only on `master`. The `master` Inno Setup script currently packages only
   the executable and README and does not include `LICENSE` or
   `THIRD-PARTY-NOTICES`. Before publishing an installer built from `master`,
   add both files to `[Files]` and show the project license during setup or in
   the installed application.
2. **Release workflow execution is not verified on GitHub.** The workflow was
   updated and local packaging was simulated, but the actual GitHub Actions run
   was not executed. The prior audit also reported unrelated workflow failures
   on this branch; those are outside this licensing task.
3. **About dialog runtime verification is pending.** The About window compiles
   and `AboutSlint` is wired into the top-level tray menu, but it was not
   manually clicked in a running Windows GUI session during this task.
4. **Website links target the `master` branch.** The footer links to `LICENSE`
   and `THIRD-PARTY-NOTICES` on `master`; confirm the default branch and merge
   the licensing changes before publishing the website.
5. **Legal review.** The PolyForm Noncommercial interpretation, commercial
   licensing process, and contribution license grant should be reviewed by
   qualified counsel before relying on them for enforcement or commercial
   transactions.
6. **Icon provenance assumption.** The Carambola ICO/PNG and SVG UI icons have
   no external provenance metadata. Confirm they are original project assets
   before publication if any were sourced externally.
7. **Historical audit documents.** Existing `PROJECT_AUDIT_REPORT.md` and
   `PROJECT_STATUS.md` still contain pre-remediation findings describing the
   absence of a license and Slint noncompliance. They were treated as historical
   context and were not rewritten by this task.
8. **cargo-about custom-license warning.** The tool does not automatically
   harvest the Slint crate `LICENSES/` file for the custom Slint license
   reference. The official text is manually preserved and verified; consider
   refining the tool configuration later to remove the warning.

## 12. Final status

**PASS WITH WARNINGS**

The project now has a coherent PolyForm Noncommercial 1.0.0 licensing model,
copyright notice, contribution process, Slint Royalty-Free 2.0 attribution,
third-party notices, public documentation updates, and release-archive license
inclusion. Remaining warnings are the absent installer packaging on this branch,
the unexecuted GitHub release workflow, pending GUI/manual verification, and the
documented `cargo-about` Slint harvest warning.

## Appendix A — Cargo dependency license audit

This table covers all third-party packages in `cargo metadata` for the locked
manifest, including target-specific entries. `Windows release` marks packages in
the resolved Windows x86_64 release graph used to generate
`THIRD-PARTY-NOTICES`.

| Package | Version | License expression | Dependency relationship | Scope | Compatibility | Notices/attribution | Unresolved |
|---|---|---|---|---|---|---|---|
| ab_glyph | 0.2.32 | Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| ab_glyph_rasterizer | 0.1.10 | Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| accesskit | 0.24.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| accesskit_atspi_common | 0.19.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| accesskit_consumer | 0.38.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| accesskit_ios | 0.1.2 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| accesskit_macos | 0.26.3 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| accesskit_unix | 0.22.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| accesskit_windows | 0.34.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| accesskit_winit | 0.33.2 | Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| ahash | 0.8.12 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| aho-corasick | 1.1.5 | Unlicense OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| allocator-api2 | 0.2.21 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| android_system_properties | 0.1.6 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| android-activity | 0.6.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| android-properties | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| annotate-snippets | 0.12.17 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| anstream | 1.0.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| anstyle | 1.0.14 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| anstyle-parse | 1.0.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| anstyle-query | 1.1.5 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| anstyle-wincon | 3.0.11 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| arboard | 3.7.0 | MIT OR Apache-2.0 | Direct (macOS/Linux); transitive on Windows | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| arc-swap | 1.9.3 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| arrayref | 0.3.9 | BSD-2-Clause | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| arrayvec | 0.7.8 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| ash | 0.38.0+1.3.281 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| as-raw-xcb-connection | 1.0.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| async-broadcast | 0.7.2 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| async-channel | 2.5.0 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| async-executor | 1.14.1 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| async-io | 2.6.0 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| async-lock | 3.5.0 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| async-process | 2.5.0 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| async-recursion | 1.2.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| async-signal | 0.2.14 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| async-task | 4.7.1 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| async-trait | 0.1.92 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| atspi | 0.29.0 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| atspi-common | 0.13.0 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| atspi-proxies | 0.13.0 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| autocfg | 1.5.1 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| base64 | 0.23.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| bincode | 2.0.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| bindgen | 0.72.1 | BSD-3-Clause | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| bitflags | 1.3.2 | MIT/Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| bit-set | 0.10.0 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| bit-vec | 0.9.1 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| block2 | 0.5.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| block2 | 0.6.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| blocking | 1.7.0 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| borsh | 1.8.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| bumpalo | 3.20.3 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| by_address | 1.2.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| byteorder-lite | 0.1.0 | Unlicense OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| bytes | 1.12.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| calloop | 0.13.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| calloop | 0.14.5 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| calloop-wayland-source | 0.3.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| cc | 1.11.0 | MIT OR Apache-2.0 | Direct | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| cexpr | 0.6.0 | Apache-2.0/MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| cfg_aliases | 0.2.2 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| cgl | 0.3.2 | MIT / Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| chrono | 0.4.45 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| clang-sys | 1.9.1 | Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| clipboard-win | 5.4.3 | BSL-1.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| clru | 0.6.3 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| codespan-reporting | 0.13.1 | Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| color_quant | 1.1.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| colorchoice | 1.0.5 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| combine | 4.6.9 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| concurrent-queue | 2.5.0 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| const-field-offset | 0.2.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| const-field-offset-macro | 0.2.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| convert_case | 0.10.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| core-foundation | 0.9.4 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| core-graphics | 0.23.2 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| core-graphics-types | 0.1.3 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| countme | 3.0.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| crc32fast | 1.5.4 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| critical-section | 1.2.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| crossbeam-channel | 0.5.17 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| crossbeam-queue | 0.3.14 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| crunchy | 0.2.4 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| ctor | 0.10.1 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| cursor-icon | 1.2.0 | MIT OR Apache-2.0 OR Zlib | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| data-url | 0.3.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| defmt | 1.2.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| defmt-macros | 1.2.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| defmt-parser | 1.1.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| derive_more | 2.1.1 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| derive_more-impl | 2.1.1 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| dispatch | 0.2.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| dlib | 0.5.3 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| document-features | 0.2.12 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| downcast-rs | 1.2.1 | MIT/Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| dpi | 0.1.2 | Apache-2.0 AND MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| drm | 0.14.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| drm-ffi | 0.9.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| drm-fourcc | 2.2.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| drm-sys | 0.8.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| dtor | 0.8.1 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| either | 1.19.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| embed-resource | 3.0.12 | MIT | Direct | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| endi | 1.1.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| enumflags2 | 0.7.12 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| enumflags2_derive | 0.7.12 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| env_filter | 2.0.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| env_logger | 0.11.11 | MIT OR Apache-2.0 | Direct | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| errno | 0.3.14 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| error-code | 3.4.0 | BSL-1.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| euclid | 0.22.14 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| event-listener | 5.4.2 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| fax | 0.2.7 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| femtovg | 0.27.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| field-offset | 0.3.6 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| filetime | 0.2.29 | MIT/Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| find-msvc-tools | 0.1.15 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| fixed_decimal | 0.7.3 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| fixedbitset | 0.5.7 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| flate2 | 1.1.10 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| float-cmp | 0.9.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| fnv | 1.0.7 | Apache-2.0 / MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| foldhash | 0.1.5 | Zlib | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| foldhash | 0.2.0 | Zlib | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| fontdb | 0.24.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| fontique | 0.11.1 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| font-types | 0.12.7 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| foreign-types | 0.5.0 | MIT/Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| foreign-types-macros | 0.2.4 | MIT/Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| foreign-types-shared | 0.3.1 | MIT/Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| form_urlencoded | 1.2.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| futures | 0.3.34 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| futures-lite | 2.6.1 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| gbm | 0.18.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| gbm-sys | 0.4.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| gethostname | 1.1.0 | Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| getrandom | 0.4.3 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| gif | 0.14.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| gl_generator | 0.14.0 | Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| glob | 0.3.4 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| glow | 0.18.0 | MIT OR Apache-2.0 OR Zlib | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| glutin | 0.32.3 | Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| glutin_egl_sys | 0.7.1 | Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| glutin_glx_sys | 0.6.1 | Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| glutin_wgl_sys | 0.6.1 | Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| glutin-winit | 0.5.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| gpu-allocator | 0.28.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| grid | 1.0.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| half | 2.7.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| harfrust | 0.12.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| hashbrown | 0.14.5 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| hashbrown | 0.15.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| hashbrown | 0.17.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| heck | 0.5.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| hermit-abi | 0.3.9 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| hermit-abi | 0.5.3 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| hex | 0.4.3 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| htmlparser | 0.2.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| iana-time-zone | 0.1.65 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| iana-time-zone-haiku | 0.1.2 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| icu_collections | 2.4.0 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| icu_decimal | 2.4.0 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| icu_decimal_data | 2.4.0 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| icu_locale_core | 2.4.0 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| icu_locale_fallback | 2.4.0 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| icu_locale_fallback_data | 2.4.0 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| icu_normalizer | 2.4.0 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| icu_plurals | 2.4.0 | Unicode-3.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| icu_plurals_data | 2.4.0 | Unicode-3.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| icu_properties | 2.4.0 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| icu_properties_data | 2.4.0 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| icu_provider | 2.4.0 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| icu_segmenter | 2.4.0 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| icu_segmenter_data | 2.4.0 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| idna | 1.1.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| image | 0.25.10 | MIT OR Apache-2.0 | Direct | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| imagesize | 0.15.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| image-webp | 0.2.4 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| imgref | 1.12.3 | CC0-1.0 OR Apache-2.0 | Transitive | Windows release | Compatible | Not required by selected license; retained for transparency | None |
| indexmap | 2.14.2 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| input | 0.10.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| input-sys | 1.19.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| io-lifetimes | 1.0.11 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| i-slint-backend-linuxkms | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Transitive | Other target only | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| i-slint-backend-selector | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Transitive | Windows release | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None; full Slint text manually verified |
| i-slint-backend-testing | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Transitive | Other target only | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| i-slint-backend-winit | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Transitive | Windows release | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None; full Slint text manually verified |
| i-slint-common | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Transitive | Windows release | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None; full Slint text manually verified |
| i-slint-compiler | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Transitive | Windows release | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None; full Slint text manually verified |
| i-slint-core | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Transitive | Windows release | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None; full Slint text manually verified |
| i-slint-core-macros | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Transitive | Windows release | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None; full Slint text manually verified |
| i-slint-renderer-femtovg | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Transitive | Windows release | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None; full Slint text manually verified |
| i-slint-renderer-skia | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Transitive | Other target only | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| i-slint-renderer-software | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Transitive | Windows release | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None; full Slint text manually verified |
| itertools | 0.13.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| itertools | 0.15.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| itoa | 1.0.18 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| jiff | 0.2.39 | Unlicense OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| jiff-core | 0.1.2 | Unlicense OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| jiff-static | 0.2.39 | Unlicense OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| jni | 0.22.4 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| jni-macros | 0.22.4 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| jni-sys | 0.3.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| jni-sys | 0.4.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| jni-sys-macros | 0.4.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| jobserver | 0.1.35 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| js-sys | 0.3.107 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| keyboard-types | 0.7.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| khronos_api | 3.1.0 | Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| ksni | 0.3.7 | Unlicense | Transitive | Other target only | Compatible | Not required by selected license; retained for transparency | None for Windows release; not built for Windows |
| kurbo | 0.13.1 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| lazy_static | 1.5.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| libc | 0.2.191 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| libloading | 0.8.9 | ISC | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| libm | 0.2.16 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| libredox | 0.1.25 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| libseat | 0.2.4 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| libseat-sys | 0.2.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| libudev-sys | 0.1.4 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| linebender_resource_handle | 0.1.1 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| linux-raw-sys | 0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| linux-raw-sys | 0.9.4 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| litemap | 0.8.3 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| litrs | 1.0.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| log | 0.4.35 | MIT OR Apache-2.0 | Direct | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| lyon_algorithms | 1.0.22 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| lyon_extra | 1.1.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| lyon_geom | 1.0.20 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| lyon_path | 1.0.19 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| memchr | 2.8.3 | Unlicense OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| memmap2 | 0.9.12 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| memoffset | 0.9.1 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| minimal-lexical | 0.2.1 | MIT/Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| moxcms | 0.8.1 | BSD-3-Clause OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| muda | 0.19.3 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| naga | 30.0.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| naga-types | 30.0.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| natord | 1.0.9 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| ndk | 0.9.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| ndk-context | 0.1.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| ndk-sys | 0.6.0+11769913 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| nix | 0.31.3 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| nom | 7.1.3 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| nom | 8.0.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| num_enum | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| num_enum_derive | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| objc2 | 0.5.3 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2 | 0.6.5 | MIT | Direct | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-app-kit | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | Direct | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-cloud-kit | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-cloud-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-contacts | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-core-data | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-core-data | 0.3.2 | Zlib OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-core-graphics | 0.3.2 | Zlib OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-core-image | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-core-image | 0.3.2 | Zlib OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-core-location | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-core-text | 0.3.2 | Zlib OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-core-video | 0.3.2 | Zlib OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-encode | 4.1.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-foundation | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-foundation | 0.3.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-io-surface | 0.3.2 | Zlib OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-link-presentation | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-metal | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-metal | 0.3.2 | Zlib OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-quartz-core | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-quartz-core | 0.3.2 | Zlib OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-symbols | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-ui-kit | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-ui-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-uniform-type-identifiers | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc2-user-notifications | 0.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| objc-sys | 0.3.5 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| once_cell_polyfill | 1.70.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| orbclient | 0.3.55 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| ordered-float | 5.5.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| ordered-stream | 0.2.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| os_pipe | 1.2.3 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| owned_ttf_parser | 0.25.1 | Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| parking | 2.2.1 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| parlance | 0.1.1 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| parley | 0.11.1 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| parley_data | 0.11.1 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| pastey | 0.2.3 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| petgraph | 0.8.3 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| phf | 0.13.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| phf_generator | 0.13.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| phf_macros | 0.13.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| phf_shared | 0.13.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| pico-args | 0.5.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| pin-project | 1.1.13 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| pin-project-internal | 1.1.13 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| pin-project-lite | 0.2.17 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| pin-utils | 0.1.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| pin-weak | 1.1.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| piper | 0.2.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| plain | 0.2.3 | MIT/Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| png | 0.18.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| polling | 3.11.0 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| polycool | 0.4.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| portable-atomic | 1.15.0 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| portable-atomic-util | 0.2.8 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| potential_utf | 0.1.6 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| presser | 0.3.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| prettyplease | 0.2.37 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| profiling | 1.0.18 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| pulldown-cmark | 0.13.6 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| pxfm | 0.1.30 | BSD-3-Clause OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| quick-error | 2.0.1 | MIT/Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| quick-xml | 0.41.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| quote | 1.0.47 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| range-alloc | 0.1.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | Direct | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| raw-window-metal | 1.1.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| rayon | 1.12.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| read-fonts | 0.41.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| redox_syscall | 0.4.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| redox_syscall | 0.5.18 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| redox_syscall | 0.9.5 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| r-efi | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | Transitive | Other target only | Compatible (MIT/Apache selected; LGPL not used) | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| r-efi | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | Transitive | Other target only | Compatible (MIT/Apache selected; LGPL not used) | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| regex | 1.13.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| regex-automata | 0.4.18 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| regex-syntax | 0.8.11 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| renderdoc-sys | 1.1.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| resvg | 0.48.1 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| rgb | 0.8.53 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| rowan | 0.17.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| roxmltree | 0.21.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| rspolib | 0.1.2 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| rustc-hash | 1.1.0 | Apache-2.0/MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| rustc-hash | 2.1.3 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| rustix | 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| rustix | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| same-file | 1.0.6 | Unlicense/MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| scoped-tls | 1.0.1 | MIT/Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| scoped-tls-hkt | 0.1.5 | MIT/Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| sctk-adwaita | 0.10.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| semver | 1.0.28 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| serde | 1.0.229 | MIT OR Apache-2.0 | Direct | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | Direct | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| serde_spanned | 1.1.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| shlex | 1.3.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| shlex | 2.0.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| signal-hook-registry | 1.4.8 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| simd_cesu8 | 1.2.0 | Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| simd-adler32 | 0.3.10 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| simplecss | 0.2.2 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| siphasher | 1.0.4 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| skia-bindings | 0.153.3 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| skia-safe | 0.153.3 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| skrifa | 0.44.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| slab | 0.4.12 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| slint | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Direct | Windows release | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None; full Slint text manually verified |
| slint-build | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Direct | Windows release | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None; full Slint text manually verified |
| slint-macros | 1.18.1 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 | Transitive | Windows release | Compatible (Slint RF 2.0 selected) | Required; AboutSlint + website badge + THIRD-PARTY-NOTICES | None; full Slint text manually verified |
| slotmap | 1.1.1 | Zlib | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| smallvec | 1.16.4 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| smithay-client-toolkit | 0.19.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| smol_str | 0.2.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| smol_str | 0.3.7 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| snafu | 0.8.9 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| snafu-derive | 0.8.9 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| softbuffer | 0.4.8 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| spin_on | 0.1.1 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| spirv | 0.4.0+sdk-1.4.341.0 | Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| strict-num | 0.1.1 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| strum | 0.28.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| strum_macros | 0.28.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| svgtypes | 0.16.1 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| swash | 0.2.10 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| syn | 2.0.119 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| syn | 3.0.9 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| synstructure | 0.14.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| sys-locale | 0.3.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| taffy | 0.10.1 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| tar | 0.4.46 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| task-local | 0.1.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| text-size | 1.1.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| tiff | 0.11.3 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| tiny-skia | 0.11.4 | BSD-3-Clause | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| tiny-skia | 0.12.0 | BSD-3-Clause | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| tiny-skia-path | 0.11.4 | BSD-3-Clause | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| tiny-skia-path | 0.12.0 | BSD-3-Clause | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| tinystr | 0.8.5 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| tinyvec | 1.13.3 | Zlib OR Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| tiny-xlib | 0.2.5 | MIT OR Apache-2.0 OR Zlib | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| tokio | 1.54.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| toml | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| toml_datetime | 1.1.2+spec-1.1.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| toml_edit | 0.25.18+spec-1.1.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| toml_parser | 1.1.5+spec-1.1.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| toml_writer | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| tracing | 0.1.44 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| tracing-attributes | 0.1.31 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| tracing-core | 0.1.36 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| tree_magic_mini | 3.2.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| typed-index-collections | 3.5.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| udev | 0.9.3 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| uds_windows | 1.2.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| unicase | 2.10.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| unicode-bidi | 0.3.18 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| unicode-linebreak | 0.1.5 | Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| unicode-script | 0.5.9 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| unicode-segmentation | 1.13.3 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| unicode-vo | 0.1.0 | MIT/Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| unicode-width | 0.2.3 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| unicode-xid | 0.2.6 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| unty | 0.0.4 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| url | 2.5.8 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| usvg | 0.48.1 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| uuid | 1.29.0 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| version_check | 0.9.5 | MIT/Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| vswhom | 0.1.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| vswhom-sys | 0.1.3 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| vtable | 0.5.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| vtable-macro | 0.5.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| walkdir | 2.5.0 | Unlicense/MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wasip2 | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wasm-bindgen | 0.2.130 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wasm-bindgen-futures | 0.4.80 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wasm-bindgen-macro | 0.2.130 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wasm-bindgen-macro-support | 0.2.130 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wasm-bindgen-shared | 0.2.130 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wayland-backend | 0.3.17 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wayland-client | 0.31.15 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wayland-csd-frame | 0.3.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wayland-cursor | 0.31.14 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wayland-protocols | 0.32.13 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wayland-protocols-plasma | 0.3.12 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wayland-protocols-wlr | 0.3.12 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wayland-scanner | 0.31.11 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wayland-sys | 0.31.11 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| webbrowser | 1.2.6 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| web-sys | 0.3.107 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| web-time | 1.1.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| weezl | 0.1.12 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| wgpu | 30.0.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wgpu-core | 30.0.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wgpu-core-deps-apple | 30.0.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wgpu-core-deps-windows-linux-android | 30.0.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wgpu-hal | 30.0.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wgpu-naga-bridge | 30.0.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wgpu-types | 30.0.1 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| winapi-util | 0.1.11 | Unlicense OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows | 0.62.2 | MIT OR Apache-2.0 | Direct | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows_aarch64_gnullvm | 0.48.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_aarch64_msvc | 0.48.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_aarch64_msvc | 0.52.6 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_i686_gnu | 0.48.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_i686_msvc | 0.48.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_x86_64_gnu | 0.48.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_x86_64_gnullvm | 0.48.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_x86_64_msvc | 0.48.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows-future | 0.3.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows-sys | 0.48.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows-sys | 0.59.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows-targets | 0.48.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| winit | 0.30.13 | Apache-2.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| winnow | 1.0.4 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| winreg | 0.56.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| wit-bindgen | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| wl-clipboard-rs | 0.9.5 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| writeable | 0.6.4 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| write-fonts | 0.50.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| x11-dl | 2.21.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| x11rb | 0.13.2 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| x11rb-protocol | 0.13.2 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| xattr | 1.7.0 | MIT OR Apache-2.0 | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| xcursor | 0.3.11 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| xkbcommon | 0.9.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| xkbcommon-dl | 0.4.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| xkeysym | 0.2.1 | MIT OR Apache-2.0 OR Zlib | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| xml-rs | 0.8.29 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| xmlwriter | 0.1.0 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| yazi | 0.2.2 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| yeslogic-fontconfig-sys | 6.0.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| yoke | 0.8.4 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| yoke-derive | 0.8.4 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| zbus | 5.19.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| zbus_macros | 5.19.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| zbus_names | 4.3.5 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| zbus_xml | 5.2.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| zbus-lockstep | 0.5.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| zbus-lockstep-macros | 0.5.2 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| zcheapstr | 1.2.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| zeno | 0.3.3 | Apache-2.0 OR MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| zerocopy | 0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| zerocopy-derive | 0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| zerofrom | 0.1.8 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| zerotrie | 0.2.5 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| zerovec | 0.11.9 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| zerovec-derive | 0.11.7 | Unicode-3.0 | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| zlib-rs | 0.6.8 | Zlib | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| zmij | 1.0.23 | MIT | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| zune-core | 0.5.3 | MIT OR Apache-2.0 OR Zlib | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| zune-jpeg | 0.5.15 | MIT OR Apache-2.0 OR Zlib | Transitive | Windows release | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None |
| zvariant | 5.15.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| zvariant_derive | 5.15.1 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |
| zvariant_utils | 4.2.0 | MIT | Transitive | Other target only | Compatible | Required; preserved in THIRD-PARTY-NOTICES | None for Windows release; not built for Windows |

## Appendix B — Website npm dependency audit

This table covers all locked packages in `website/package-lock.json`.

| Package | Version | License expression | Direct/Transitive | Scope | Compatibility | Notices/attribution | Unresolved |
|---|---|---|---|---|---|---|---|
| @types/react-dom | 18.3.7 | MIT | Direct | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @types/react | 18.3.31 | MIT | Direct | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| csstype | 3.2.3 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @types/prop-types | 15.7.15 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| typescript | 5.9.3 | Apache-2.0 | Direct | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| vite | 6.4.5 | MIT | Direct | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| fsevents | 2.3.3 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| tinyglobby | 0.2.17 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| picomatch | 4.0.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| fdir | 6.5.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| rollup | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-win32-x64-msvc | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-win32-x64-gnu | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-win32-ia32-msvc | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-win32-arm64-msvc | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-openharmony-arm64 | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-openbsd-x64 | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-linux-x64-musl | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-linux-x64-gnu | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-linux-s390x-gnu | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-linux-riscv64-musl | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-linux-riscv64-gnu | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-linux-ppc64-musl | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-linux-ppc64-gnu | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-linux-loong64-musl | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-linux-loong64-gnu | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-linux-arm64-musl | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-linux-arm64-gnu | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-linux-arm-musleabihf | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-linux-arm-gnueabihf | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-freebsd-x64 | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-freebsd-arm64 | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-darwin-x64 | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-darwin-arm64 | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-android-arm64 | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rollup/rollup-android-arm-eabi | 4.66.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @napi-rs/lzma-linux-x64-gnu | 1.5.1 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @types/estree | 1.0.9 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| postcss | 8.5.32 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| source-map-js | 1.2.2 | BSD-3-Clause | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| picocolors | 1.1.1 | ISC | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| nanoid | 3.3.20 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| picomatch | 4.0.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| fdir | 6.5.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| esbuild | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/win32-x64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/win32-ia32 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/win32-arm64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/sunos-x64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/openharmony-arm64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/openbsd-x64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/openbsd-arm64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/netbsd-x64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/netbsd-arm64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/linux-x64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/linux-s390x | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/linux-riscv64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/linux-ppc64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/linux-mips64el | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/linux-loong64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/linux-ia32 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/linux-arm64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/linux-arm | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/freebsd-x64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/freebsd-arm64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/darwin-x64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/darwin-arm64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/android-x64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/android-arm64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/android-arm | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @esbuild/aix-ppc64 | 0.25.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @vitejs/plugin-react | 4.7.0 | MIT | Direct | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| react-refresh | 0.17.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @types/babel__core | 7.20.5 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @types/babel__traverse | 7.28.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/types | 7.29.11 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/helper-validator-identifier | 7.29.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/helper-string-parser | 7.29.11 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @types/babel__template | 7.4.4 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/parser | 7.29.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @types/babel__generator | 7.27.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @rolldown/pluginutils | 1.0.0-beta.27 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/plugin-transform-react-jsx-source | 7.29.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/helper-plugin-utils | 7.29.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/plugin-transform-react-jsx-self | 7.29.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/core | 7.29.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| semver | 6.3.1 | ISC | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| json5 | 2.2.3 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| gensync | 1.0.0-beta.2 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| debug | 4.4.3 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| ms | 2.1.3 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| convert-source-map | 2.0.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @jridgewell/remapping | 2.3.5 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @jridgewell/trace-mapping | 0.3.31 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @jridgewell/sourcemap-codec | 1.6.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @jridgewell/resolve-uri | 3.1.2 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @jridgewell/gen-mapping | 0.3.13 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/traverse | 7.29.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/template | 7.29.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/code-frame | 7.29.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| js-tokens | 4.0.0 | MIT | Transitive | Website runtime | Compatible | Required; React MIT notice in THIRD-PARTY-NOTICES | None; not in desktop release |
| @babel/helper-globals | 7.29.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/generator | 7.29.12 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| jsesc | 3.1.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/helpers | 7.29.10 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/helper-module-transforms | 7.29.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/helper-module-imports | 7.29.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/helper-compilation-targets | 7.29.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| lru-cache | 5.1.1 | ISC | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| yallist | 3.1.1 | ISC | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| browserslist | 4.29.5 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| update-browserslist-db | 1.3.4 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| escalade | 3.2.0 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| node-releases | 2.0.62 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| electron-to-chromium | 1.5.468 | ISC | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| caniuse-lite | 1.0.30001820 | CC-BY-4.0 | Transitive | Website build/development | Compatible (attribution required) | Attribution required; build-time only | None; not in desktop release |
| baseline-browser-mapping | 2.11.34 | Apache-2.0 | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/helper-validator-option | 7.29.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| @babel/compat-data | 7.29.7 | MIT | Transitive | Website build/development | Compatible | Required; license metadata in package-lock.json | None; not in desktop release |
| react-dom | 18.3.1 | MIT | Direct | Website runtime | Compatible | Required; React MIT notice in THIRD-PARTY-NOTICES | None; not in desktop release |
| scheduler | 0.23.2 | MIT | Transitive | Website runtime | Compatible | Required; React MIT notice in THIRD-PARTY-NOTICES | None; not in desktop release |
| loose-envify | 1.4.0 | MIT | Transitive | Website runtime | Compatible | Required; React MIT notice in THIRD-PARTY-NOTICES | None; not in desktop release |
| react | 18.3.1 | MIT | Direct | Website runtime | Compatible | Required; React MIT notice in THIRD-PARTY-NOTICES | None; not in desktop release |

