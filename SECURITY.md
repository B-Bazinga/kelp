# Security

## Report a problem

Please don't open a public issue. Use [**Report a vulnerability**](https://github.com/B-Bazinga/kelp/security/advisories/new), which only the maintainers can read. Say what you did, what happened, and which version you have.

Only the newest release gets fixes.

## What matters most

- **Agents.** Kelp passes an agent's question to you and your answer back. Anything that gets a command approved without a deliberate press is serious. Text from agents is treated as untrusted and shown as plain words.
- **The pipe** between Kelp and the `kelp` command, which only your Windows account can open.
- **The Pouch and clipboard history**, encrypted with a key that Windows keeps for your account. Copies that a password manager marks as private are left out.
- **Widgets.** A widget is data. It must never be able to run code, read files, or reach an address it did not name before you added it.
- **The installer**, which is not signed yet. Download it only from the [releases](https://github.com/B-Bazinga/kelp/releases) of this repository.
