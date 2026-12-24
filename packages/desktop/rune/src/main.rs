use open_api_desktop::{state, theme, view};
use rune::{App, AppSpec, Cx, El};

fn view_fn(s: &state::State, cx: &mut Cx<state::State>) -> El {
    let kit = theme::linear_kit(s.theme.effective(cx.system_dark()));
    view::view(s, &kit)
}

fn poll(s: &mut state::State, _: f64, tx: &mut rune::Tx) -> bool {
    s.poll(tx)
}

fn main() {
    let path = rune::extra_args().first().map(std::path::PathBuf::from);
    let spec = AppSpec {
        on_key: Some(state::on_key),
        poll: Some(poll),
        min_size: Some((980.0, 560.0)),
        ..AppSpec::without_init("open.api Desktop", (1280.0, 800.0), view_fn)
    };
    let app = App::new(spec);
    let handle = app.handle();
    app.init(move || {
        let mut s = state::State::new(handle);
        if let Some(path) = path {
            s.open_path(path);
        }
        s
    })
    .run();
}
