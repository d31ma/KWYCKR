# Security Policy

## Report a Vulnerability

Report it privately on GitHub:
[open a private report](https://github.com/d31ma/KWYCKR/security/advisories/new).

If GitHub does not show you a report form, open a normal issue that says only
"I want to report a security problem". Write no details in it. A maintainer
then opens a private channel for you.

Never put these in a public issue, discussion or pull request:

- a vulnerability that is not fixed yet;
- an exploit;
- a secret, such as a password or a key;
- private user data.

A useful report has:

- the commit or the version;
- the operating system, the build target and the configuration;
- the smallest example that shows the problem;
- the harm you expect;
- a workaround, if you know one;
- whether you think someone already uses the problem in an attack.

## What Happens Next

The maintainers:

1. confirm that they received the report;
2. talk with you in private;
3. find the affected versions;
4. tell you the plan to fix the problem and to publish it.

There are no promised response times yet. The maintainers will publish them
before the first supported release.

## Supported Versions

There is no supported release yet. Security fixes go into the `develop`
branch. The older versions on the releases page are not supported.

## How Fixes Are Published

- Critical fixes come before new features.
- A published release file is never replaced. A fix gets a new version.
- A target with a serious problem can lose its support tier. The other targets
  keep theirs.
- A workaround is documented only if it is safe when it fails.

## Scope

[docs/THREAT_MODEL.md](docs/THREAT_MODEL.md) describes the risks and the
controls. These parts are the most sensitive:

- parsers;
- the rules that keep file access inside the allowed folders;
- template escaping;
- the bridge between a page and the native app;
- web view isolation in native apps;
- build tools and hooks that KWYCKR starts;
- installers;
- CI (continuous integration) and signing.
