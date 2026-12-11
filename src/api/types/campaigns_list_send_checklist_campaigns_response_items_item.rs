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

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListSendChecklistCampaignsResponseItemsItem {
    /// Details about the specific feedback item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    /// The heading for the specific item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// The ID for the specific item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// The item type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<ListSendChecklistCampaignsResponseItemsItemType>,
}

impl ListSendChecklistCampaignsResponseItemsItem {
    pub fn builder() -> ListSendChecklistCampaignsResponseItemsItemBuilder {
        <ListSendChecklistCampaignsResponseItemsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSendChecklistCampaignsResponseItemsItemBuilder {
    details: Option<String>,
    heading: Option<String>,
    id: Option<i64>,
    r#type: Option<ListSendChecklistCampaignsResponseItemsItemType>,
}

impl ListSendChecklistCampaignsResponseItemsItemBuilder {
    pub fn details(mut self, value: impl Into<String>) -> Self {
        self.details = Some(value.into());
        self
    }

    pub fn heading(mut self, value: impl Into<String>) -> Self {
        self.heading = Some(value.into());
        self
    }

    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn r#type(mut self, value: ListSendChecklistCampaignsResponseItemsItemType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListSendChecklistCampaignsResponseItemsItem`].
    pub fn build(self) -> Result<ListSendChecklistCampaignsResponseItemsItem, BuildError> {
        Ok(ListSendChecklistCampaignsResponseItemsItem {
            details: self.details,
            heading: self.heading,
            id: self.id,
            r#type: self.r#type,
        })
    }
}
