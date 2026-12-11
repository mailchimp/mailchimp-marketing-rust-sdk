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

/// The verified domains currently on the account.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListVerifiedDomainsResponse {
    /// The domains on the account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domains: Option<Vec<ListVerifiedDomainsResponseDomainsItem>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListVerifiedDomainsResponse {
    pub fn builder() -> ListVerifiedDomainsResponseBuilder {
        <ListVerifiedDomainsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListVerifiedDomainsResponseBuilder {
    domains: Option<Vec<ListVerifiedDomainsResponseDomainsItem>>,
    total_items: Option<i64>,
}

impl ListVerifiedDomainsResponseBuilder {
    pub fn domains(mut self, value: Vec<ListVerifiedDomainsResponseDomainsItem>) -> Self {
        self.domains = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListVerifiedDomainsResponse`].
    pub fn build(self) -> Result<ListVerifiedDomainsResponse, BuildError> {
        Ok(ListVerifiedDomainsResponse {
            domains: self.domains,
            total_items: self.total_items,
        })
    }
}
