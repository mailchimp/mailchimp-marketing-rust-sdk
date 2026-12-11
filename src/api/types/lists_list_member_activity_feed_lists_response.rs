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

/// The member activity events for a given member.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListMemberActivityFeedListsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListMemberActivityFeedListsResponseLinksItem>>,
    /// An array of objects, each representing a contact event. There are multiple possible types, see the [activity schema documentation](https://mailchimp.com/developer/marketing/docs/alternative-schemas/#activity-schemas).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity: Option<Vec<serde_json::Value>>,
    /// The MD5 hash of the lowercase version of the list member's email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_id: Option<String>,
    /// The list id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_id: Option<String>,
}

impl ListMemberActivityFeedListsResponse {
    pub fn builder() -> ListMemberActivityFeedListsResponseBuilder {
        <ListMemberActivityFeedListsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListMemberActivityFeedListsResponseBuilder {
    links: Option<Vec<ListMemberActivityFeedListsResponseLinksItem>>,
    activity: Option<Vec<serde_json::Value>>,
    email_id: Option<String>,
    list_id: Option<String>,
}

impl ListMemberActivityFeedListsResponseBuilder {
    pub fn links(mut self, value: Vec<ListMemberActivityFeedListsResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn activity(mut self, value: Vec<serde_json::Value>) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn email_id(mut self, value: impl Into<String>) -> Self {
        self.email_id = Some(value.into());
        self
    }

    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListMemberActivityFeedListsResponse`].
    pub fn build(self) -> Result<ListMemberActivityFeedListsResponse, BuildError> {
        Ok(ListMemberActivityFeedListsResponse {
            links: self.links,
            activity: self.activity,
            email_id: self.email_id,
            list_id: self.list_id,
        })
    }
}
