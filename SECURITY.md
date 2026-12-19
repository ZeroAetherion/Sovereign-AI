# Security policy

## Reporting a vulnerability

Please report vulnerabilities **privately**, through **GitHub Private Vulnerability Reporting**
(GitHub Security Advisories). Do not open a public issue, pull request or discussion for them.

Open the repository's **Security** tab and choose **Report a vulnerability**, or go to
`https://github.com/ZeroAetherion/Sovereign-AI/security/advisories/new`. Only you and the
maintainers can see the report, and the fix can be prepared in a private fork linked to the
advisory. If you cannot use GitHub, use the contact details at https://origin1985.com.

Please include the affected commit or release, the component (a module in `src-tauri/src/`, a
provider, the frontend), the impact as you understand it, and steps or a proof of concept to
reproduce it. We will acknowledge your report, keep you informed while we work on a fix, and
credit you in the advisory unless you prefer to stay anonymous. Please give us a reasonable time
to release a fix before disclosing publicly.

Vulnerabilities in Tauri, WebView2, an AI provider's CLI or service, or another dependency should
also go to their upstream projects. If you are not sure where a bug lives, report it here and we
will route it.

### Supported versions

Sovereign AI is pre-1.0 software. Fixes go to the `main` branch and the latest release. Older
releases are not maintained.

## What counts as a vulnerability

Sovereign AI always runs as Administrator, so the bar is high. Examples of what we want to hear
about:

- A way for model output, web content, a file or another program to run a command, change the
  system or skip the confirmation step of the safety tiers without your approval.
- A way around the Tier 3 safeguards (System Restore checkpoint, `.reg` backup) or the audit log.
- API keys, sign-in tokens or other secrets leaking into logs, chat history, the audit log, error
  messages or a provider other than their issuer.
- Code running in the webview reaching a Tauri command or capability it should not have.
- A non-administrator user or process using Sovereign AI to gain elevation.

## Known limits

- **Not audited.** Sovereign AI has had no independent security audit.
- **Cloud models see what you send them.** Requests to a cloud provider leave the machine under
  that provider's terms; use a local model (for example Ollama) if that matters to you.
- **Elevated by design.** Approve system changes only when you understand them.
