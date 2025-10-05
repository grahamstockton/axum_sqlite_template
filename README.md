Prerequisite installs
* sqlite
* sqlx-cli (`cargo install sqlx-cli`)

Setup steps
* if database not already on machine, run `sqlx database create --database-name=sqlite://database.db`
* set up database by running `sqlx migrate run`

Commands
* start server with `cargo run`
* build with `cargo build`
* test with `cargo test`