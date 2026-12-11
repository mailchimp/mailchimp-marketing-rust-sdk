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

/// An array of objects, each representing an authorized application.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAuthorizedAppsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListAuthorizedAppsResponseLinksItem>>,
    /// An array of objects, each representing an authorized application.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apps: Option<Vec<ListAuthorizedAppsResponseAppsItem>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListAuthorizedAppsResponse {
    pub fn builder() -> ListAuthorizedAppsResponseBuilder {
        <ListAuthorizedAppsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAuthorizedAppsResponseBuilder {
    links: Option<Vec<ListAuthorizedAppsResponseLinksItem>>,
    apps: Option<Vec<ListAuthorizedAppsResponseAppsItem>>,
    total_items: Option<i64>,
}

impl ListAuthorizedAppsResponseBuilder {
    pub fn links(mut self, value: Vec<ListAuthorizedAppsResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn apps(mut self, value: Vec<ListAuthorizedAppsResponseAppsItem>) -> Self {
        self.apps = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAuthorizedAppsResponse`].
    pub fn build(self) -> Result<ListAuthorizedAppsResponse, BuildError> {
        Ok(ListAuthorizedAppsResponse {
            links: self.links,
            apps: self.apps,
            total_items: self.total_items,
        })
    }
}
