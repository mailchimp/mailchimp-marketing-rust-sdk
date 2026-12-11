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

/// A list of URLs and unique IDs included in HTML and plain-text versions of a campaign.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListClickDetailsReportsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListClickDetailsReportsResponseLinksItem>>,
    /// The campaign id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
    /// An array of objects, each representing a specific URL contained in the campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub urls_clicked: Option<Vec<ClickDetailReport>>,
}

impl ListClickDetailsReportsResponse {
    pub fn builder() -> ListClickDetailsReportsResponseBuilder {
        <ListClickDetailsReportsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListClickDetailsReportsResponseBuilder {
    links: Option<Vec<ListClickDetailsReportsResponseLinksItem>>,
    campaign_id: Option<String>,
    total_items: Option<i64>,
    urls_clicked: Option<Vec<ClickDetailReport>>,
}

impl ListClickDetailsReportsResponseBuilder {
    pub fn links(mut self, value: Vec<ListClickDetailsReportsResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn campaign_id(mut self, value: impl Into<String>) -> Self {
        self.campaign_id = Some(value.into());
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    pub fn urls_clicked(mut self, value: Vec<ClickDetailReport>) -> Self {
        self.urls_clicked = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListClickDetailsReportsResponse`].
    pub fn build(self) -> Result<ListClickDetailsReportsResponse, BuildError> {
        Ok(ListClickDetailsReportsResponse {
            links: self.links,
            campaign_id: self.campaign_id,
            total_items: self.total_items,
            urls_clicked: self.urls_clicked,
        })
    }
}
