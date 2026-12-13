use laravel::prelude::*;

mod version;

pub fn routes(route: &mut Router) {
    version::routes(route);
}
