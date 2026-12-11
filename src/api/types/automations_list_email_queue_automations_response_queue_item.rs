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

/// Information about subscribers in an Automation email queue.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListEmailQueueAutomationsResponseQueueItem {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<Vec<ListEmailQueueAutomationsResponseQueueItemLinksItemItem>>>,
    /// The list member's email address.
    #[serde(default)]
    pub email_address: String,
    /// A string that uniquely identifies an email in an Automation workflow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_id: Option<String>,
    /// The MD5 hash of the lowercase version of the list member's email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A string that uniquely identifies a list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_id: Option<String>,
    /// The date and time of the next send for the workflow email in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub next_send: Option<DateTime<FixedOffset>>,
    /// A string that uniquely identifies an Automation workflow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow_id: Option<String>,
}

impl ListEmailQueueAutomationsResponseQueueItem {
    pub fn builder() -> ListEmailQueueAutomationsResponseQueueItemBuilder {
        <ListEmailQueueAutomationsResponseQueueItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListEmailQueueAutomationsResponseQueueItemBuilder {
    links: Option<Vec<Vec<ListEmailQueueAutomationsResponseQueueItemLinksItemItem>>>,
    email_address: Option<String>,
    email_id: Option<String>,
    id: Option<String>,
    list_id: Option<String>,
    next_send: Option<DateTime<FixedOffset>>,
    workflow_id: Option<String>,
}

impl ListEmailQueueAutomationsResponseQueueItemBuilder {
    pub fn links(
        mut self,
        value: Vec<Vec<ListEmailQueueAutomationsResponseQueueItemLinksItemItem>>,
    ) -> Self {
        self.links = Some(value);
        self
    }

    pub fn email_address(mut self, value: impl Into<String>) -> Self {
        self.email_address = Some(value.into());
        self
    }

    pub fn email_id(mut self, value: impl Into<String>) -> Self {
        self.email_id = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn next_send(mut self, value: DateTime<FixedOffset>) -> Self {
        self.next_send = Some(value);
        self
    }

    pub fn workflow_id(mut self, value: impl Into<String>) -> Self {
        self.workflow_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListEmailQueueAutomationsResponseQueueItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email_address`](ListEmailQueueAutomationsResponseQueueItemBuilder::email_address)
    pub fn build(self) -> Result<ListEmailQueueAutomationsResponseQueueItem, BuildError> {
        Ok(ListEmailQueueAutomationsResponseQueueItem {
            links: self.links,
            email_address: self
                .email_address
                .ok_or_else(|| BuildError::missing_field("email_address"))?,
            email_id: self.email_id,
            id: self.id,
            list_id: self.list_id,
            next_send: self.next_send,
            workflow_id: self.workflow_id,
        })
    }
}
