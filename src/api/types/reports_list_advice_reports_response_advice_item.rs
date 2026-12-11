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

/// Campaign feedback details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAdviceReportsResponseAdviceItem {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListAdviceReportsResponseAdviceItemLinksItem>>,
    /// The advice message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The sentiment type for a feedback message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<ListAdviceReportsResponseAdviceItemType>,
}

impl ListAdviceReportsResponseAdviceItem {
    pub fn builder() -> ListAdviceReportsResponseAdviceItemBuilder {
        <ListAdviceReportsResponseAdviceItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAdviceReportsResponseAdviceItemBuilder {
    links: Option<Vec<ListAdviceReportsResponseAdviceItemLinksItem>>,
    message: Option<String>,
    r#type: Option<ListAdviceReportsResponseAdviceItemType>,
}

impl ListAdviceReportsResponseAdviceItemBuilder {
    pub fn links(mut self, value: Vec<ListAdviceReportsResponseAdviceItemLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: ListAdviceReportsResponseAdviceItemType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAdviceReportsResponseAdviceItem`].
    pub fn build(self) -> Result<ListAdviceReportsResponseAdviceItem, BuildError> {
        Ok(ListAdviceReportsResponseAdviceItem {
            links: self.links,
            message: self.message,
            r#type: self.r#type,
        })
    }
}
