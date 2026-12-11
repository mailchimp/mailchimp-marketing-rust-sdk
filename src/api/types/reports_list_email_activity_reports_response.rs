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

/// A list of member's subscriber activity in a specific campaign.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListEmailActivityReportsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListEmailActivityReportsResponseLinksItem>>,
    /// The unique id for the sent campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<String>,
    /// An array of members that were sent the campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emails: Option<Vec<EmailActivity>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListEmailActivityReportsResponse {
    pub fn builder() -> ListEmailActivityReportsResponseBuilder {
        <ListEmailActivityReportsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListEmailActivityReportsResponseBuilder {
    links: Option<Vec<ListEmailActivityReportsResponseLinksItem>>,
    campaign_id: Option<String>,
    emails: Option<Vec<EmailActivity>>,
    total_items: Option<i64>,
}

impl ListEmailActivityReportsResponseBuilder {
    pub fn links(mut self, value: Vec<ListEmailActivityReportsResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn campaign_id(mut self, value: impl Into<String>) -> Self {
        self.campaign_id = Some(value.into());
        self
    }

    pub fn emails(mut self, value: Vec<EmailActivity>) -> Self {
        self.emails = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListEmailActivityReportsResponse`].
    pub fn build(self) -> Result<ListEmailActivityReportsResponse, BuildError> {
        Ok(ListEmailActivityReportsResponse {
            links: self.links,
            campaign_id: self.campaign_id,
            emails: self.emails,
            total_items: self.total_items,
        })
    }
}
