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

/// A collection of landing pages.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListLandingPagesResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListLandingPagesResponseLinksItem>>,
    /// The landing pages on the account
    #[serde(skip_serializing_if = "Option::is_none")]
    pub landing_pages: Option<Vec<LandingPage>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListLandingPagesResponse {
    pub fn builder() -> ListLandingPagesResponseBuilder {
        <ListLandingPagesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListLandingPagesResponseBuilder {
    links: Option<Vec<ListLandingPagesResponseLinksItem>>,
    landing_pages: Option<Vec<LandingPage>>,
    total_items: Option<i64>,
}

impl ListLandingPagesResponseBuilder {
    pub fn links(mut self, value: Vec<ListLandingPagesResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn landing_pages(mut self, value: Vec<LandingPage>) -> Self {
        self.landing_pages = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListLandingPagesResponse`].
    pub fn build(self) -> Result<ListLandingPagesResponse, BuildError> {
        Ok(ListLandingPagesResponse {
            links: self.links,
            landing_pages: self.landing_pages,
            total_items: self.total_items,
        })
    }
}
