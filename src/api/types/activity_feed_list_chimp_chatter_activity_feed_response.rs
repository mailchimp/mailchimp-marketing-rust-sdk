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

/// An array of Chimp Chatter messages. There's a maximum of 200 messages present for an account.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListChimpChatterActivityFeedResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListChimpChatterActivityFeedResponseLinksItem>>,
    /// An array of Chimp Chatter messages. There's a maximum of 200 messages present for an account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chimp_chatter: Option<Vec<ListChimpChatterActivityFeedResponseChimpChatterItem>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListChimpChatterActivityFeedResponse {
    pub fn builder() -> ListChimpChatterActivityFeedResponseBuilder {
        <ListChimpChatterActivityFeedResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListChimpChatterActivityFeedResponseBuilder {
    links: Option<Vec<ListChimpChatterActivityFeedResponseLinksItem>>,
    chimp_chatter: Option<Vec<ListChimpChatterActivityFeedResponseChimpChatterItem>>,
    total_items: Option<i64>,
}

impl ListChimpChatterActivityFeedResponseBuilder {
    pub fn links(mut self, value: Vec<ListChimpChatterActivityFeedResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn chimp_chatter(
        mut self,
        value: Vec<ListChimpChatterActivityFeedResponseChimpChatterItem>,
    ) -> Self {
        self.chimp_chatter = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListChimpChatterActivityFeedResponse`].
    pub fn build(self) -> Result<ListChimpChatterActivityFeedResponse, BuildError> {
        Ok(ListChimpChatterActivityFeedResponse {
            links: self.links,
            chimp_chatter: self.chimp_chatter,
            total_items: self.total_items,
        })
    }
}
