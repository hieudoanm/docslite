use docslite_compass::{state, theme, view};
use rune::{App, AppSpec, Cx, El};

fn view_fn(s: &state::State, cx: &mut Cx<state::State>) -> El {
    let kit = theme::linear_kit(cx.system_dark());
    view::view(s, &kit)
}

fn poll(s: &mut state::State, _: f64, _tx: &mut rune::Tx) -> bool {
    s.poll()
}

fn main() {
    // `docslite-compass <db> [collection] [filter-json]` — open a database,
    // optionally jump to a collection (optionally filtered) with the first
    // document selected.
    let mut args = std::env::args().skip(1);
    let path = args.next().map(std::path::PathBuf::from);
    let collection = args.next();
    let filter = args.next();
    let spec = AppSpec {
        on_key: Some(state::on_key),
        poll: Some(poll),
        min_size: Some((900.0, 500.0)),
        ..AppSpec::without_init("docslite Compass", (1280.0, 800.0), view_fn)
    };
    App::new(spec)
        .init(move || {
            let mut s = state::State::new();
            if let Some(p) = path {
                s.open_path(p);
                if let Some(coll) = collection {
                    s.select_collection(&coll);
                    if let Some(f) = filter {
                        s.query = rune::TextEdit::new(f);
                        s.run_query();
                    }
                    s.select_first_doc();
                }
            }
            s
        })
        .run();
}
