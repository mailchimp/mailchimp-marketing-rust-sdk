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

/// A list of reports containing child campaigns for a specific campaign.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListSubReportsReportsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListSubReportsReportsResponseLinksItem>>,
    /// Unique identifier of the parent campaign
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
    /// An array of objects, each representing a report resource.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reports: Option<Vec<CampaignReport>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListSubReportsReportsResponse {
    pub fn builder() -> ListSubReportsReportsResponseBuilder {
        <ListSubReportsReportsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSubReportsReportsResponseBuilder {
    links: Option<Vec<ListSubReportsReportsResponseLinksItem>>,
    campaign_id: Option<String>,
    reports: Option<Vec<CampaignReport>>,
    total_items: Option<i64>,
}

impl ListSubReportsReportsResponseBuilder {
    pub fn links(mut self, value: Vec<ListSubReportsReportsResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn campaign_id(mut self, value: impl Into<String>) -> Self {
        self.campaign_id = Some(value.into());
        self
    }

    pub fn reports(mut self, value: Vec<CampaignReport>) -> Self {
        self.reports = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListSubReportsReportsResponse`].
    pub fn build(self) -> Result<ListSubReportsReportsResponse, BuildError> {
        Ok(ListSubReportsReportsResponse {
            links: self.links,
            campaign_id: self.campaign_id,
            reports: self.reports,
            total_items: self.total_items,
        })
    }
}
