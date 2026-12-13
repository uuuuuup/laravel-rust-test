use laravel::prelude::*;

use crate::http::handlers::dashboard;

pub fn routes(route: &mut Router) {
    route.get("/", async || Redirect::to("/dashboard"));
    route.get("/dashboard", dashboard::show);

    route.fallback(async || laravel::abort(404));
}
