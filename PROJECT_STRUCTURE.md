# Project structure

The repository contains the native Windows application and a separate static
marketing website.

```text
carambola/
├── .github/
│   ├── workflows/
│   │   ├── release-native.yml      # Tagged native Windows x64 release
│   │   └── windows-native-tests.yml
│   └── pull_request_template.md    # Contribution acknowledgement
├── installer/windows/
│   ├── carambola.iss               # Inno Setup installer definition
│   └── INSTALLATION.txt
├── LICENSES/
│   └── Slint-Royalty-Free-2.0.md   # Preserved third-party license text
├── native-app/
│   ├── assets/                 # Windows icon and compiled version resource input
│   ├── src/core/               # Image, geometry, annotation, settings, OCR state
│   ├── src/platform/           # Windows and experimental OS adapters
│   ├── tools/                  # Release metadata checks and user-facing tools
│   ├── ui/                     # Slint overlay and About dialog
│   ├── vendor/winit-0.30.13/   # Cargo-patched Winit source
│   ├── about.toml              # cargo-about accepted licenses and clarifications
│   ├── about.hbs               # Third-party notices template
│   ├── Cargo.toml              # Technical version source; zero patch maps to public MAJOR.MINOR
│   └── Cargo.lock
├── website/                    # Independent React/Vite marketing site
├── scripts/                    # Local Windows installer build command
├── ARCHITECTURE.md
├── CONTRIBUTING.md
├── IMPLEMENTATION_PLAN.md
├── LICENSE
├── LICENSING_COMPLIANCE_REPORT.md
├── NATIVE_MIGRATION_PLAN.md
├── PROJECT_STRUCTURE.md
├── README.md
├── RELEASE_NOTES.md
├── TECHNICAL_DECISIONS.md
└── THIRD-PARTY-NOTICES
```

Rust commands run from `native-app/`. Website commands run from `website/`;
the marketing site is deployed independently through Cloudflare Workers. Build
outputs, dependency folders, and release artifacts are ignored rather than
committed.
