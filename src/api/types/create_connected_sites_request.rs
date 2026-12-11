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

pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateConnectedSitesRequest {
    /// The connected site domain.
    #[serde(default)]
    pub domain: String,
    /// The unique identifier for the site.
    #[serde(default)]
    pub foreign_id: String,
    /// The unique identifier for the list associated with the connected site. Optional on create. Required before enabling the Mailchimp tracking pixel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_id: Option<String>,
}

impl CreateConnectedSitesRequest {
    pub fn builder() -> CreateConnectedSitesRequestBuilder {
        <CreateConnectedSitesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateConnectedSitesRequestBuilder {
    domain: Option<String>,
    foreign_id: Option<String>,
    list_id: Option<String>,
}

impl CreateConnectedSitesRequestBuilder {
    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
        self
    }

    pub fn foreign_id(mut self, value: impl Into<String>) -> Self {
        self.foreign_id = Some(value.into());
        self
    }

    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateConnectedSitesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`domain`](CreateConnectedSitesRequestBuilder::domain)
    /// - [`foreign_id`](CreateConnectedSitesRequestBuilder::foreign_id)
    pub fn build(self) -> Result<CreateConnectedSitesRequest, BuildError> {
        Ok(CreateConnectedSitesRequest {
            domain: self
                .domain
                .ok_or_else(|| BuildError::missing_field("domain"))?,
            foreign_id: self
                .foreign_id
                .ok_or_else(|| BuildError::missing_field("foreign_id"))?,
            list_id: self.list_id,
        })
    }
}
