<div align="center">

<a href="https://github.com/CorvusSoftware">
  <img src="https://github.com/CorvusSoftware.png" alt="CorvusSoftware organization logo" width="112" height="112">
</a>

# CorvusLLM

**An open-source, local-first foundation for independent personal AI.**

*Chat · Companion · Work*

[![Architecture](https://img.shields.io/badge/Architecture-Flutter%20%2B%20Rust%20%2B%20C%2B%2B-02569B?style=plastic)](docs/architecture/STACK.md)
[![Remote inference](https://img.shields.io/badge/Inference-Multi--provider%20API-4169E1?style=plastic)](docs/features/MODELS.md)
[![Local inference](https://img.shields.io/badge/Inference-GGUF-2E8B57?style=plastic)](docs/features/MODELS.md)
[![License AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0-663399?style=plastic&logo=gnu&logoColor=white)](LICENSE)

[Vision](#why-corvusllm) · [Architecture](docs/architecture/ARCHITECTURE.md) · [Documentation](docs/README.md) · [Roadmap](docs/roadmap/ROADMAP.md) · [Contributing](#community-and-contributions)

</div>

---

## Why CorvusLLM?

**CorvusLLM** is an independent project designed to bring local GGUF inference, remote language-model APIs and personal AI workflows together in one multilingual, cross-platform application.

Its guiding principles are a minimal interface, user-controlled data, explicit cloud consent and freedom to choose between compatible models and providers. The project is designed for local-first use without making a hosted AI service a mandatory dependency.

## Three experiences, one foundation

| Experience | Purpose |
| --- | --- |
| **Chat** | A clean conversational workspace for local and remote models, streaming responses and conversation history. |
| **Companion** | A personal assistant designed for persistent goals, controlled memory, scheduled activities and proactive assistance. |
| **Work** | A dedicated environment for bounded, multi-step tasks, tool-assisted workflows and deliverables. |

These are product objectives, not a claim that every feature is available. See the [product specification](docs/features/EXPERIENCES.md) and [roadmap](docs/roadmap/ROADMAP.md) for verified progress and limitations.

## Architecture

CorvusLLM follows a modular, polyglot architecture with clearly defined boundaries.

| Layer | Technology direction |
| --- | --- |
| Application | Dart · Flutter |
| Core and orchestration | Rust |
| Native inference | C / C++ · llama.cpp · GGUF |
| Data | SQL · SQLite; optional server-side persistence |
| Tools and extensions | MCP; isolated extensions where justified |
| Localization | Locale-aware UI, translation catalogs and right-to-left support |

The architecture targets Android, iOS and desktop platforms, with a separate adaptation for the web. Actual compatibility, dependencies, supported devices and implementation status are maintained in the documentation.

Local, cloud and automatic model selection share a common policy: remote processing must be explicitly permitted. Continuous Companion execution requires a configured persistent runtime; a closed mobile application alone is not a permanent worker.

## Getting started

Browse the [development guide](docs/development/DEVELOPMENT.md) for the current prerequisites, verified setup and build instructions. See the [deployment guide](docs/operations/DEPLOYMENT.md) for installation, self-hosting and release information as they become available.

This README is deliberately **version-neutral**. Supported platforms, commands, release status and feature availability are documented in the relevant guides rather than duplicated here.

## Documentation

| Topic | Documentation |
| --- | --- |
| Product vision and experience | [Vision](docs/product/VISION.md) · [Chat, Companion and Work](docs/features/EXPERIENCES.md) |
| Local models, APIs and routing | [Models and providers](docs/features/MODELS.md) |
| Architecture and technology | [Architecture](docs/architecture/ARCHITECTURE.md) · [Stack](docs/architecture/STACK.md) |
| Repository structure | [Module boundaries](docs/architecture/REPOSITORY.md) |
| Multilingual support | [Localization](docs/product/LOCALIZATION.md) |
| Privacy and permissions | [Security](docs/security/SECURITY.md) |
| Engineering and testing | [Development](docs/development/DEVELOPMENT.md) · [Quality](docs/development/QUALITY.md) |
| Operations and deployment | [Deployment](docs/operations/DEPLOYMENT.md) |
| Licensing and third-party components | [Licensing](docs/legal/LICENSING.md) |
| Project direction and progress | [Roadmap](docs/roadmap/ROADMAP.md) |

See the [complete documentation index](docs/README.md) for all project references.

## Community and contributions

Contributions are welcome through [GitHub issues](https://github.com/CorvusSoftware/CorvusLLM/issues) and [pull requests](https://github.com/CorvusSoftware/CorvusLLM/pulls).

Before contributing, read the [development guide](docs/development/DEVELOPMENT.md), [quality requirements](docs/development/QUALITY.md) and [agent instructions](AGENTS.md). Keep changes modular, tested and documented. Never include API keys, private conversations or model weights in a contribution.

For security concerns, follow the [security documentation](docs/security/SECURITY.md) and use a private reporting channel when available; do not disclose exploitable details in public issues.

## License

CorvusLLM is licensed under the **GNU Affero General Public License v3.0 only** ([AGPL-3.0-only](LICENSE)).

Third-party dependencies, model weights, datasets and remote services may have separate license terms and usage requirements. See the [licensing documentation](docs/legal/LICENSING.md) for details.

---

<div align="center">
  <sub>Built openly by <a href="https://github.com/CorvusSoftware">CorvusSoftware</a> · Local-first · Provider-independent · Community-driven</sub>
</div>
