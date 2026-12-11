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

/// Campaigns and Snippets found for given search term.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListSearchCampaignsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListSearchCampaignsResponseLinksItem>>,
    /// An array of matching campaigns and snippets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<Vec<ListSearchCampaignsResponseResultsItem>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListSearchCampaignsResponse {
    pub fn builder() -> ListSearchCampaignsResponseBuilder {
        <ListSearchCampaignsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSearchCampaignsResponseBuilder {
    links: Option<Vec<ListSearchCampaignsResponseLinksItem>>,
    results: Option<Vec<ListSearchCampaignsResponseResultsItem>>,
    total_items: Option<i64>,
}

impl ListSearchCampaignsResponseBuilder {
    pub fn links(mut self, value: Vec<ListSearchCampaignsResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn results(mut self, value: Vec<ListSearchCampaignsResponseResultsItem>) -> Self {
        self.results = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListSearchCampaignsResponse`].
    pub fn build(self) -> Result<ListSearchCampaignsResponse, BuildError> {
        Ok(ListSearchCampaignsResponse {
            links: self.links,
            results: self.results,
            total_items: self.total_items,
        })
    }
}
