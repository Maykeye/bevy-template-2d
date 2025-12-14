# Bevy game template

This project is a sample game template.

It has plugins, it has tests.

The game is inspired by BSD robots: you run around the map,
but instead of teleport I gave a gun. There is no game over.

## Game logic, plugins
The game itself is intentionally simple, everything is ~1 kLoC and,
what crucial, is written into single main.rs file. Real project should split plugins apart.
The only plugin moved outside is WorldInspectorPlugin.

`DESIGN.md` is included as it shows in which order systems are run, as otherwise
figuring out what occurs when is extremely hard in non-imperative bevy.

## Not included
Changing scheduling, UI, restarts, etc

## Tests
Tests are less simplified. `test.sh` is included to tell to use `cargo nextest`, not `cargo test`.
`rstest` is included to make parametrized tests.
Tests toolage is split into two parts: `test_helper.rs` has useful functions(like setting up plugins),
and (some) logic test: `test_enemies` and `test_utils`
