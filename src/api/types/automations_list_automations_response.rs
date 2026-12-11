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

/// An array of objects, each representing an Automation workflow.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListAutomationsResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListAutomationsResponseLinksItem>>,
    /// An array of objects, each representing an Automation workflow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automations: Option<Vec<AutomationWorkflow>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListAutomationsResponse {
    pub fn builder() -> ListAutomationsResponseBuilder {
        <ListAutomationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAutomationsResponseBuilder {
    links: Option<Vec<ListAutomationsResponseLinksItem>>,
    automations: Option<Vec<AutomationWorkflow>>,
    total_items: Option<i64>,
}

impl ListAutomationsResponseBuilder {
    pub fn links(mut self, value: Vec<ListAutomationsResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn automations(mut self, value: Vec<AutomationWorkflow>) -> Self {
        self.automations = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAutomationsResponse`].
    pub fn build(self) -> Result<ListAutomationsResponse, BuildError> {
        Ok(ListAutomationsResponse {
            links: self.links,
            automations: self.automations,
            total_items: self.total_items,
        })
    }
}
