// Copyright © 2026 Intuit Inc.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// SPDX-License-Identifier: Apache-2.0

//! Core client infrastructure

pub mod flexible_datetime;
mod http_client;
pub mod number_serializers;
mod oauth_token_provider;
pub mod pagination;
mod query_parameter_builder;
mod request_options;
mod utils;

pub use http_client::{
    ByteStream, HttpClient, OAuthConfig, OAuthTokenExchangeConfig, RawResponse, RequestExecutor,
};
pub use oauth_token_provider::OAuthTokenProvider;
pub use pagination::{AsyncPaginator, PaginationResult, SyncPaginator};
pub use query_parameter_builder::{parse_structured_query, QueryBuilder, QueryBuilderError};
pub use request_options::RequestOptions;
pub use utils::join_url;
