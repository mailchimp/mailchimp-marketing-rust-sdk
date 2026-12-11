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

/// A folder used to organize campaigns.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CampaignFoldersFoldersItem {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<CampaignFoldersFoldersItemLinksItem>>,
    /// The number of campaigns in the folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// A string that uniquely identifies this campaign folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The name of the folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl CampaignFoldersFoldersItem {
    pub fn builder() -> CampaignFoldersFoldersItemBuilder {
        <CampaignFoldersFoldersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CampaignFoldersFoldersItemBuilder {
    links: Option<Vec<CampaignFoldersFoldersItemLinksItem>>,
    count: Option<i64>,
    id: Option<String>,
    name: Option<String>,
}

impl CampaignFoldersFoldersItemBuilder {
    pub fn links(mut self, value: Vec<CampaignFoldersFoldersItemLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CampaignFoldersFoldersItem`].
    pub fn build(self) -> Result<CampaignFoldersFoldersItem, BuildError> {
        Ok(CampaignFoldersFoldersItem {
            links: self.links,
            count: self.count,
            id: self.id,
            name: self.name,
        })
    }
}
