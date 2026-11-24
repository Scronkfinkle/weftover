# Putting Weftover on the web

    nix build .#web -o result-web
    rsync -rl --checksum --delete-after --chmod=D755,F644 result-web/ HOST:/srv/weftover/

`--delete-after` empties anything else in the target folder, so give Weftover
its own. Add `Caddyfile` to the server's and reload Caddy. Only the first
upload needs that.

`--checksum` matters: files from Nix all carry the same date.

The web build uses the `public` feature, which leaves out weaves from
Atwater's 1928 book until 1 January 2027 (see `core/structures/mod.rs`).
The desktop build has everything.
