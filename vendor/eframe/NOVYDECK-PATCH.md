# NovyDeck patch

Unmodified `eframe` 0.31.1 from crates.io, except one change in `src/native/run.rs`
(`check_redraw_requests`), marked `NovyDeck patch`.

On Windows a hidden window never receives `WM_PAINT`. eframe switched the event loop to
`ControlFlow::Poll` while waiting for that paint, so one repaint request sent while NovyDeck sat in
the notification area kept a full core busy. A repaint request for a hidden window is now dropped:
Windows sends a paint by itself when the window is shown again.

The same goes for a minimized window: eframe ran the whole UI for each request and painted nothing.
