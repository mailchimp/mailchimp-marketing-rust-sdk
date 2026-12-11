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

/// A collection of events for a given contact
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListMemberEventsListsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListMemberEventsListsResponseLinksItem>>,
    /// An array of objects, each representing an event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<ListMemberEventsListsResponseEventsItem>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListMemberEventsListsResponse {
    pub fn builder() -> ListMemberEventsListsResponseBuilder {
        <ListMemberEventsListsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMemberEventsListsResponseBuilder {
    links: Option<Vec<ListMemberEventsListsResponseLinksItem>>,
    events: Option<Vec<ListMemberEventsListsResponseEventsItem>>,
    total_items: Option<i64>,
}

impl ListMemberEventsListsResponseBuilder {
    pub fn links(mut self, value: Vec<ListMemberEventsListsResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn events(mut self, value: Vec<ListMemberEventsListsResponseEventsItem>) -> Self {
        self.events = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListMemberEventsListsResponse`].
    pub fn build(self) -> Result<ListMemberEventsListsResponse, BuildError> {
        Ok(ListMemberEventsListsResponse {
            links: self.links,
            events: self.events,
            total_items: self.total_items,
        })
    }
}
