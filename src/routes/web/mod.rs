use laravel::prelude::*;

mod dashboard;

pub fn routes(route: &mut Router) {
    route.get("/", async || Redirect::to("/dashboard"));
    dashboard::routes(route);

    route.fallback(async || laravel::abort(404));
}
