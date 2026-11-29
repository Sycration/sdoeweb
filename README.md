# sdoeweb

A web server for the sdoe design-of-experiments engine. It offers the features of the sdoe desktop application (setup, designs, runs, analysis, optimisation and design evaluation) as server-rendered HTML and CSS pages. There is no JavaScript and no WebAssembly: every calculation runs on the server, with the Rust crate `sdoe-core` as the engine.

## Build and run

The engine is a git dependency on <https://github.com/Sycration/sdoe>.

```sh
cargo build --release
./target/release/sdoeweb            # http://127.0.0.1:8080/
./target/release/sdoeweb --bind 0.0.0.0 --port 9000 --log-level debug
```

The result is a single binary with no files to install. The pages, style sheet, user manual and the 74 example projects are compiled into it. It stops on Ctrl-C or SIGTERM.

## Options

| Option | Environment variable | Default | Meaning |
|---|---|---|---|
| `-b`, `--bind <ADDRESS>` | `SDOEWEB_BIND` | `127.0.0.1` | Address to listen on |
| `-p`, `--port <PORT>` | `SDOEWEB_PORT` | `8080` | Port to listen on |
| `-l`, `--log-level <LEVEL>` | `SDOEWEB_LOG` | `info` | `error`, `warn`, `info`, `debug`, `trace` (`RUST_LOG` replaces it with a filter expression) |
| `--log-format <FORMAT>` | `SDOEWEB_LOG_FORMAT` | `text` | `text` or `json` |
| `--log-file <FILE>` | `SDOEWEB_LOG_FILE` | standard error | Append the log to a file |
| `--no-access-log` | | | No log line per request |
| `--max-request-mib <MIB>` | `SDOEWEB_MAX_REQUEST_MIB` | `32` | Largest request, in MiB |
| `--max-concurrent <N>` | `SDOEWEB_MAX_CONCURRENT` | number of CPUs | Calculations at the same time |
| `--timeout <SECONDS>` | `SDOEWEB_TIMEOUT` | `300` | Time limit of a request (status 504 after it) |
| `--queue-timeout <SECONDS>` | `SDOEWEB_QUEUE_TIMEOUT` | `60` | Wait for a free calculation slot (status 503 after it) |
| `--max-history-kib <KIB>` | `SDOEWEB_MAX_HISTORY_KIB` | `2048` | Largest page state with the undo history, in KiB |

`--help` prints the same list. The log has one line per request at the `info` level and one line per engine command at the `debug` level; see [docs/web.md](docs/web.md#logging).

## Addresses

| Address | Answer |
|---|---|
| `GET /`, `POST /` | The application: a new project, and the page for a submitted form (or a downloaded file) |
| `GET /help`, `GET /help/<page>` | The user manual, with search (`?q=`) |
| `GET /style.css`, `GET /favicon.svg` | Style sheet and icon |
| `GET /healthz` | The text `ok` |

## Design

- **No stored data.** There are no accounts, cookies, files or databases on the server. The project is carried in a hidden form field of every page (JSON, deflated, base64) together with the undo history (up to 40 steps each way) and the settings of the pages. Each request loads the project into a new engine, runs the command and returns the next page. Opening the address again starts an empty project.
- **Files.** Save downloads the project as a `.sdoe` file, and Open uploads one. Runs (CSV), the HTML report and the R script are downloads. Uploads are read into memory and not stored.
- **One form per page.** The tab buttons, the file actions and the page actions are submit buttons of the same form, so the edits of a page are applied before any action. The Enter key presses a hidden Apply button.
- **Results are computed again** each time a page that shows them is displayed, because the server keeps no results.
- **Calculations** run on blocking threads, limited by `--max-concurrent`, `--queue-timeout` and `--timeout`.
- **Manual.** The user manual in `docs/` is shown at `/help`. [docs/web.md](docs/web.md) describes the web version in detail, including the differences from the desktop application.

## Deployment

The server provides neither TLS nor authentication. For use outside a trusted network, bind it to `127.0.0.1` and run a reverse proxy (nginx, Caddy, …) that provides both. The pages use addresses at the root of the host, so the server cannot be served under a path prefix. Set the request size limit of the proxy to at least `--max-request-mib` and its read timeout to at least `--timeout`. Because nothing is stored, several instances can run behind a load balancer without session affinity. A proxy configuration is in [docs/web.md](docs/web.md#running-behind-a-proxy).

## Licence

GPL-3.0-only, as sdoe.

## License

GNU Affero General Public License v3.0. See [LICENSE](LICENSE).
