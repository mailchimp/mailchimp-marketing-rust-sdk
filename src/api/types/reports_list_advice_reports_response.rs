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

/// A list of feedback based on a campaign's statistics.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAdviceReportsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListAdviceReportsResponseLinksItem>>,
    /// An array of objects, each representing a point of campaign feedback.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advice: Option<Vec<ListAdviceReportsResponseAdviceItem>>,
    /// The campaign id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListAdviceReportsResponse {
    pub fn builder() -> ListAdviceReportsResponseBuilder {
        <ListAdviceReportsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAdviceReportsResponseBuilder {
    links: Option<Vec<ListAdviceReportsResponseLinksItem>>,
    advice: Option<Vec<ListAdviceReportsResponseAdviceItem>>,
    campaign_id: Option<String>,
    total_items: Option<i64>,
}

impl ListAdviceReportsResponseBuilder {
    pub fn links(mut self, value: Vec<ListAdviceReportsResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn advice(mut self, value: Vec<ListAdviceReportsResponseAdviceItem>) -> Self {
        self.advice = Some(value);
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

    /// Consumes the builder and constructs a [`ListAdviceReportsResponse`].
    pub fn build(self) -> Result<ListAdviceReportsResponse, BuildError> {
        Ok(ListAdviceReportsResponse {
            links: self.links,
            advice: self.advice,
            campaign_id: self.campaign_id,
            total_items: self.total_items,
        })
    }
}
