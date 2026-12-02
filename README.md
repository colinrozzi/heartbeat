# heartbeat

The first actor run by the supervisors (colinrozzi/sup): a Theater wasm actor that
starts a 30-second timer and logs a numbered beat on each tick. Its chain grows with
every beat, so a running heartbeat shows in the field as its branch growing, and each
beat names its version, so an upgrade by `sup restart heartbeat <new manifest URL>` shows.

It asks for nothing but its own `self` handler and the timer.

    cargo build --release --target wasm32-unknown-unknown    # in theater's dev shell
    # manifest.toml runs the local build; a release's manifest names the release's wasm URL
