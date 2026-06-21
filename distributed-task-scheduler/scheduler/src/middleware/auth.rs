use actix_web::dev::{Service, ServiceRequest, ServiceResponse, Transform};
use actix_web::{Error, HttpMessage};
use futures_util::future::{FutureExt, LocalBoxFuture};
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use log::warn;
use std::rc::Rc;
use std::task::{Context, Poll};

pub struct AuthMiddleware {
    pub jwt_secret: String,
    pub enabled: bool,
}

impl AuthMiddleware {
    pub fn new(jwt_secret: String) -> Self {
        let enabled = jwt_secret != "change-me-in-production";
        Self { jwt_secret, enabled }
    }
}

impl<S, B> Transform<S, ServiceRequest> for AuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = AuthMiddlewareService<S>;
    type InitError = ();
    type Future = LocalBoxFuture<'static, Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        let secret = self.jwt_secret.clone();
        let enabled = self.enabled;
        async move {
            Ok(AuthMiddlewareService {
                service: Rc::new(service),
                jwt_secret: secret,
                enabled,
            })
        }
        .boxed_local()
    }
}

pub struct AuthMiddlewareService<S> {
    service: Rc<S>,
    jwt_secret: String,
    enabled: bool,
}

#[derive(serde::Deserialize)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub exp: usize,
}

impl<S, B> Service<ServiceRequest> for AuthMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<ServiceResponse<B>, Self::Error>>;

    fn poll_ready(&self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(cx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = Rc::clone(&self.service);
        let secret = self.jwt_secret.clone();
        let enabled = self.enabled;

        async move {
            if !enabled {
                return service.call(req).await;
            }

            let headers = req.headers();

            if let Some(auth_header) = headers.get("Authorization") {
                if let Ok(auth_str) = auth_header.to_str() {
                    if let Some(token) = auth_str.strip_prefix("Bearer ") {
                        match decode::<Claims>(
                            token,
                            &DecodingKey::from_secret(secret.as_bytes()),
                            &Validation::new(Algorithm::HS256),
                        ) {
                            Ok(token_data) => {
                                req.extensions_mut().insert(token_data.claims);
                                return service.call(req).await;
                            }
                            Err(e) => {
                                warn!("JWT validation failed: {}", e);
                            }
                        }
                    }
                }
            }

            let res = service.call(req).await?;
            Ok(res)
        }
        .boxed_local()
    }
}
