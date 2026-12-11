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

/// A summary of the subscribers who were removed from an Automation workflow.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListRemovedSubscribersAutomationsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<Vec<ListRemovedSubscribersAutomationsResponseLinksItemItem>>>,
    /// An array of objects, each representing a subscriber who was removed from an Automation workflow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribers: Option<Vec<SubscriberRemovedFromAutomationWorkflow>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
    /// A string that uniquely identifies an Automation workflow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow_id: Option<String>,
}

impl ListRemovedSubscribersAutomationsResponse {
    pub fn builder() -> ListRemovedSubscribersAutomationsResponseBuilder {
        <ListRemovedSubscribersAutomationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListRemovedSubscribersAutomationsResponseBuilder {
    links: Option<Vec<Vec<ListRemovedSubscribersAutomationsResponseLinksItemItem>>>,
    subscribers: Option<Vec<SubscriberRemovedFromAutomationWorkflow>>,
    total_items: Option<i64>,
    workflow_id: Option<String>,
}

impl ListRemovedSubscribersAutomationsResponseBuilder {
    pub fn links(
        mut self,
        value: Vec<Vec<ListRemovedSubscribersAutomationsResponseLinksItemItem>>,
    ) -> Self {
        self.links = Some(value);
        self
    }

    pub fn subscribers(mut self, value: Vec<SubscriberRemovedFromAutomationWorkflow>) -> Self {
        self.subscribers = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    pub fn workflow_id(mut self, value: impl Into<String>) -> Self {
        self.workflow_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListRemovedSubscribersAutomationsResponse`].
    pub fn build(self) -> Result<ListRemovedSubscribersAutomationsResponse, BuildError> {
        Ok(ListRemovedSubscribersAutomationsResponse {
            links: self.links,
            subscribers: self.subscribers,
            total_items: self.total_items,
            workflow_id: self.workflow_id,
        })
    }
}
