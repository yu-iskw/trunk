# Linter Version Detection

Trunk automatically scans for standard runtime version files to determine which
versions of language runtimes to use when running linters and formatters. This
helps keep behavior consistent across development environments and CI systems.

The following files are checked while walking up the directory tree from the
current working directory:

| Runtime   | Version file(s)                      |
|-----------|--------------------------------------|
| Python    | `.python-version`                    |
| Node.js   | `.nvmrc`, `.node-version`            |
| Ruby      | `.ruby-version`                      |
| Go        | `.go-version`                        |
| Rust      | `rust-toolchain.toml`, `rust-toolchain` |
| Terraform | `.terraform-version`                 |
| Java      | `.java-version`                      |
| .NET      | `global.json`                        |
| PHP       | `.phpenv-version`                    |
| Perl      | `.perl-version`                      |
| Lua       | `.lua-version`, `.luaenv-version`    |
| Deno      | `.dvm`                               |
| asdf      | `.tool-versions`                     |

If a `.tool-versions` file is found, versions listed in that file take
precedence for the specified runtimes.

Trunk exposes these detected versions to its runtime management subsystem so
that the corresponding linter or formatter is executed with the correct
language version.
