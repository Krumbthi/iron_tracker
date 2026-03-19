#![recursion_limit = "256"]
// Leptodon-starter
//
// Copyright (C) 2025-2026 Open Analytics NV
//
// ===========================================================================
//
// This program is free software: you can redistribute it and/or modify it
// under the terms of the Apache License as published by The Apache Software
// Foundation, either version 2 of the License, or (at your option) any later
// version.
//
// This program is distributed in the hope that it will be useful, but WITHOUT
// ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
// FOR A PARTICULAR PURPOSE. See the Apache License for more details.
//
// You should have received a copy of the Apache License along with this program.
// If not, see <http://www.apache.org/licenses/>

use cfg_if::cfg_if;

// boilerplate to run in different modes
cfg_if! {
    if #[cfg(feature = "ssr")] {

        #[tokio::main]
        async fn main() {
            use axum::Router;
            use leptos::logging::log;
            use leptos::prelude::*;
            use leptos_axum::{LeptosRoutes, generate_route_list};
            use starter::app::*;
            use starter::state::AppState;
            use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, Registry};
            use tracing_subscriber::EnvFilter;
            use tower_http::trace::TraceLayer;
            use tracing_forest::ForestLayer;
            use tracing_subscriber::Layer;

            Registry::default()
                 .with(ForestLayer::default().with_filter(
                    EnvFilter::try_from_default_env()
                        .or_else(|_| EnvFilter::try_new("starter=info,tower_http=info"))
                        .unwrap(),
                 ))
                 .init();

            dotenvy::dotenv().ok();

            let database_url = std::env::var("DATABASE_URL")
                .expect("DATABASE_URL must be set");

            let pool = starter::db::create_pool(&database_url).await;

            let conf = get_configuration(None).unwrap();
            let addr = conf.leptos_options.site_addr;
            let leptos_options = conf.leptos_options;

            // Generate the list of routes in your Leptos App
            let routes = generate_route_list(App);

            let app_state = AppState {
                pool: pool.clone(),
                leptos_options: leptos_options.clone(),
            };

            let app = Router::new()
                .nest("/api", starter::api::api_router(app_state.clone()))
                .leptos_routes(&app_state, routes, {
                    let leptos_options = leptos_options.clone();
                    move || shell(leptos_options.clone())
                })
                .fallback(leptos_axum::file_and_error_handler::<AppState, _>(shell))
                .with_state(app_state)
                .layer(TraceLayer::new_for_http());

            // run our app with hyper
            // `axum::Server` is a re-export of `hyper::Server`
            log!("listening on http://{}", &addr);
            let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
            axum::serve(listener, app.into_make_service())
                .await
                .unwrap();
        }

    } else {
        pub fn main() {
            // no client-side main function
            // unless we want this to work with e.g., Trunk for pure client-side testing
            // see lib.rs for hydration function instead

            use leptos::mount::mount_to_body;
            use overview_lib::app::App;

            mount_to_body(App)
        }
    }
}
