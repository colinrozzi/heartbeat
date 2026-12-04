# heartbeat

The first actor run by the supervisors (colinrozzi/sup): a Theater wasm actor that
starts a 15-second timer (30 s before v0.2.0) and logs a numbered beat with its uptime on each tick. Its chain grows with
every beat, so a running heartbeat shows in the field as its branch growing, and each
beat names its version, so an upgrade by `sup restart heartbeat <new manifest URL>` shows.

It asks for nothing but its own `self` handler and the timer.

    cargo build --release --target wasm32-unknown-unknown    # in theater's dev shell
    # manifest.local.toml runs that build; manifest.toml (at a tag) names that tag's release

## Releasing

Bump `version` in Cargo.toml and manifest.toml (and the tag in manifest.toml's package URL),
commit, tag `vX.Y.Z`, and attach that commit's `heartbeat.wasm` to the tag's release (v0.1.0 was
and v0.2.0 cut by hand; a release workflow, sup's actor release kit with its compile
step as cargo, is waiting on whether workflow files may be pushed). Then:

    sup start heartbeat https://raw.githubusercontent.com/colinrozzi/heartbeat/vX.Y.Z/manifest.toml
    sup restart heartbeat <the next version's manifest URL>     # a deploy
