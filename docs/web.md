# Web version

This page describes sdoeweb, the web version of sdoe: how a project is kept, the toolbar, how edits are applied, the addresses that the server answers, the limits, and the command line options. The mathematics and the project data handling are done by the engine, the Rust crate sdoe-core. The other pages of this manual apply to the web version, with the differences listed below.

## What the browser needs

Any current browser. The pages are plain HTML forms with a style sheet and inline SVG plots. They use no JavaScript, so scripts can be blocked. The colours follow the light or dark setting of the system.

## No stored data

The server has no user accounts and stores nothing between requests: no files, no database, no cookies.

- The project is carried in every page, in a hidden form field. A request sends the project to the server, the server loads it into a new engine, runs the requested calculation and returns the next page with the changed project.
- **Save** downloads the project as a `.sdoe` file. **Open** uploads such a file. The file is the only copy of the work that outlasts the browser tab.
- Opening the address of the server again (a new tab, or the address typed again) starts an empty project. Closing the tab discards the project.
- A page that came from a button carries the project as it was before the button. Reloading it makes the browser send the same form again: the calculation is repeated and the same page appears. The Back button shows an older page; the browser may warn that the page has expired. A button used on an older page continues from the project of that page, so changes made since are not part of it.
- The undo history is carried in the page as well, as earlier versions of the project. It holds up to 40 steps in each direction. When the page would be larger than the size set with `--max-history-kib`, the oldest steps are dropped first. The current project is always kept. New, Open and Open example keep the history, so Undo returns to the previous project.
- Settings of the pages, such as the selected design method and its options, the selected response, the plot settings, whether the Optimize results are shown, and the Next run values on the Runs page, are carried in the page too. They stay when another tab is shown and are cleared when New, Open or Open example loads a project. Values over 4 KiB (for example pasted text) are not kept.

Several people can use the same server at the same time without affecting each other, because no state is shared. Two tabs of one person are independent projects.

Every page carries the whole project, so a project with several hundred runs gives pages of several hundred kilobytes (every cell of a sheet is an input field).

## Toolbar and tabs

The toolbar is at the top of every page and stays in view when the page is scrolled.

| Control | Effect |
|---|---|
| New | Starts an empty project and shows the Setup tab. |
| Open, with the file field | Opens the chosen `.sdoe` file and shows the Setup tab. Without a chosen file the message "Choose a project file to open." is shown. |
| Open example, with the list | Loads the chosen example and shows the Runs tab. The list has the two built-in examples (Reactor with measured humidity, Polymer blend) and the 74 example projects of the source tree (37 pairs, each as a blank project and one with data), grouped as Biology and food, Chemistry, Field and operations and Manufacturing. |
| Save | Downloads the project as `<title>.sdoe`. |
| Undo, Redo | Step through the history of the project. A message says when there is nothing to undo or redo. |
| CSV | Downloads the runs as `<title>-runs.csv`. |
| Report | Downloads the HTML report as `<title>-report.html`. |
| R script | Downloads the R script as `<title>-analysis.R`. |
| Help | Opens this manual in a new browser tab, so that the project in the current tab stays. |

`<title>` is the project title with every character other than a letter, a digit, `-` and `_` replaced by `_`; an empty title gives `project`. Characters outside ASCII are left out of the name that the browser receives.

The tabs below the toolbar are Setup, Design, Runs, Analysis, Optimize and Evaluate. Import of data and the Next run suggestion are sections of the Runs tab, below the Runs sheet.

## Editing

Every page is one form. Changes are sent to the server when a button is used:

- **Apply** and the Enter key in a text field send the edits of the page and show the page again. The Enter key presses a hidden Apply button. In a multi-line field, Enter starts a new line.
- A tab button, Save, CSV, Report, R script and the buttons of the page apply the edits of the page first, then act. New, Open, Open example, Undo and Redo replace the project and discard the unsent edits of the page.
- Save, CSV, Report and R script download a file and leave the page as it is. The file contains the edits, because they were applied before the download; the page is not refreshed, so its fields still show the edits as unsent. Press Apply to keep them in the page.
- Each request is one undo step, however many cells it changes.
- A rejected entry is shown as a message at the top of the page. The other edits of the same request are applied.
- A drop-down list or a check box has no effect until a button sends the page. Where a list chooses what the page shows (for example the response of the Analysis tab), a button of the page (Apply, Update, Show) takes the choice.

Sheets are tables of input fields. Rows are selected with their selection box, and the buttons below the sheet (Insert row, Delete rows, Clear rows, Copy rows, and the status buttons of the Runs sheet) act on the selected rows. Copy rows shows the text of the selected rows in a field to copy from. Text copied from a spreadsheet program is pasted into the Paste field of a sheet, which opens with its title.

## Import and export

- Import of delimited text reads a file chosen with the file field of the Import data section of the Runs tab, or text pasted into the field of that section. A page with the column mapping follows. See [setup and data](setup-and-data.md#importing-data).
- CSV, Report and R script are downloaded as files by the browser. See [exporting runs as CSV](setup-and-data.md#exporting-runs-as-csv), [HTML report](setup-and-data.md#html-report) and [R script](setup-and-data.md#r-script).
- Uploaded files are read into memory for the request and are not stored. The size limit is `--max-request-mib`. Files are read as UTF-16 (with a byte order mark, or recognized by its NUL bytes), UTF-8, and otherwise Latin-1; a byte order mark at the start is ignored.

## Differences from the desktop application

- No project is stored on the server. Files are uploaded and downloaded instead of file dialogs, and there is no window title with a changed marker or a question about unsaved changes. The browser tab holds the only copy of unsaved work.
- There are no keyboard shortcuts, no arrow-key movement between cells, no selection of cell ranges, no cut, no context menus and no column resizing. Rows are selected with their boxes and text is pasted into fields.
- Plots are drawn on the server as SVG pictures. Points show their values in the tooltip of the browser. Plots do not react to clicks or dragging. Values for the profiler, the surface and the optimisation profile are entered in fields and applied with a button; the 3D surface is turned with the azimuth and elevation fields.
- Calculations run on the server, so a very large optimal design takes the time of the server. A request that takes longer than the limit of the server ends with an error.
- Results are not kept between requests. The pages that show results (Analysis, Optimize, Evaluate) compute them again each time they are shown.
- A design preview is not kept between requests. Apply repeats the preview from the same options before it writes the runs; with the same seed the result is the same. Replace runs asks for confirmation before it removes the existing runs; Undo also restores them.
- The undo history is limited to 40 steps, is carried in the page and is lost when the page is opened again.

## Addresses

| Address | Answer |
|---|---|
| `GET /` | A page with a new, empty project. |
| `POST /` | The page for a submitted form: the next page, or a file for Save, CSV, Report and R script. |
| `GET /help`, `GET /help/<page>` | This manual. `<page>` is `README`, `setup-and-data`, `designs`, `models`, `analysis`, `optimisation`, `web` or `api` (the engine API), with or without `.md`. `?q=<words>` searches. |
| `GET /style.css`, `GET /favicon.svg` | The style sheet and the icon. Browsers may keep them for an hour and a day. |
| `GET /healthz` | The text `ok`, for monitoring. |

Any other address gives a page with the status 404. Responses are compressed with gzip when the browser accepts it. HTML pages are sent with `Cache-Control: no-store`.

## Limits and errors

- **Request size.** A request larger than `--max-request-mib` is rejected. The project is part of every request, so a very large project needs a larger limit.
- **Calculation slots.** At most `--max-concurrent` requests for the application page run at the same time. Another request waits for a free slot for up to `--queue-timeout` seconds and is then answered with status 503 and the message "The server is busy. Try again in a moment."
- **Time limit.** A request that runs longer than `--timeout` is answered with status 504. The calculation is cancelled at the next checkpoint of the engine, so long searches stop soon; the slot is free for the next request after the time limit.
- **Damaged state.** A page state that cannot be read (for example from a changed form) is reported in a message and replaced by an empty project.
- A form that cannot be read is answered with status 400. A failure inside the server is answered with status 500 and logged.

The help pages, the style sheet and `/healthz` do not use calculation slots.

## Command line

```
sdoeweb [OPTIONS]
```

| Option | Environment variable | Default | Meaning |
|---|---|---|---|
| `-b`, `--bind <ADDRESS>` | `SDOEWEB_BIND` | `127.0.0.1` | Address to listen on. Use `0.0.0.0` for all interfaces, or `::` for IPv6. |
| `-p`, `--port <PORT>` | `SDOEWEB_PORT` | `8080` | Port to listen on. |
| `-l`, `--log-level <LEVEL>` | `SDOEWEB_LOG` | `info` | `error`, `warn`, `info`, `debug` or `trace`. The environment variable `RUST_LOG` replaces it with a full filter expression. |
| `--log-format <FORMAT>` | `SDOEWEB_LOG_FORMAT` | `text` | `text` or `json` (one JSON object per line). |
| `--log-file <FILE>` | `SDOEWEB_LOG_FILE` | standard error | Appends the log to a file, without colour codes in text format. |
| `--no-access-log` | | | Does not log one line per request. |
| `--max-request-mib <MIB>` | `SDOEWEB_MAX_REQUEST_MIB` | `32` | Largest request accepted, in MiB (at least 1). |
| `--max-concurrent <N>` | `SDOEWEB_MAX_CONCURRENT` | number of CPUs | Number of calculations that run at the same time (at least 1). |
| `--timeout <SECONDS>` | `SDOEWEB_TIMEOUT` | `300` | Time limit of a request. |
| `--queue-timeout <SECONDS>` | `SDOEWEB_QUEUE_TIMEOUT` | `60` | Time a request waits for a free calculation slot before it is answered with "busy". |
| `--max-history-kib <KIB>` | `SDOEWEB_MAX_HISTORY_KIB` | `2048` | Largest size of the page state with the undo history, in KiB (at least 64). |
| `-h`, `--help`, `-V`, `--version` | | | Usage and version. |

The program exits with status 2 when the log setting or the log file is not valid, and with status 1 when the server cannot start (for example when the port is in use). Ctrl-C and SIGTERM stop it after the running requests finish.

### Logging

- At the `info` level, the log has one line at the start (version, address, number of calculation slots, time limit), one line for every request (method, path, status and duration in milliseconds), and one line for every download (file name and size). Requests with a status of 400 or more are logged at `warn`, and of 500 or more at `error`.
- At the `debug` level, it also has one line for every engine command with its duration and result, and one line for every processed form with its button.
- Warnings are logged when no calculation slot is free, and errors when a request fails or runs out of time.
- `--no-access-log` removes the request lines only.

## Running behind a proxy

The server provides no TLS and no authentication. Anyone who can reach it can use its processors. For use on a network, bind it to `127.0.0.1` and run a reverse proxy that provides TLS and, if needed, a login or a limit on request rates.

- The pages use addresses that start at the root (`/style.css`, `/help`), so the server must be served at the root of a host name, not under a path prefix.
- The proxy must pass requests of up to `--max-request-mib` (for nginx, `client_max_body_size`) and must wait at least `--timeout` seconds for an answer (`proxy_read_timeout`).
- Nothing is stored, so several instances can run behind a load balancer without sticky sessions.

```
location / {
    proxy_pass http://127.0.0.1:8080;
    client_max_body_size 32m;
    proxy_read_timeout 310s;
}
```
