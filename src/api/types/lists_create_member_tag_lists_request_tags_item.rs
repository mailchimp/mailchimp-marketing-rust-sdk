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

/// Add or remove tags on a member by declaring a tag either active or inactive on a member.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateMemberTagListsRequestTagsItem {
    /// The name of the tag.
    #[serde(default)]
    pub name: String,
    /// The status for the tag on the member, pass in active to add a tag or inactive to remove it.
    pub status: CreateMemberTagListsRequestTagsItemStatus,
}

impl CreateMemberTagListsRequestTagsItem {
    pub fn builder() -> CreateMemberTagListsRequestTagsItemBuilder {
        <CreateMemberTagListsRequestTagsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateMemberTagListsRequestTagsItemBuilder {
    name: Option<String>,
    status: Option<CreateMemberTagListsRequestTagsItemStatus>,
}

impl CreateMemberTagListsRequestTagsItemBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn status(mut self, value: CreateMemberTagListsRequestTagsItemStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateMemberTagListsRequestTagsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](CreateMemberTagListsRequestTagsItemBuilder::name)
    /// - [`status`](CreateMemberTagListsRequestTagsItemBuilder::status)
    pub fn build(self) -> Result<CreateMemberTagListsRequestTagsItem, BuildError> {
        Ok(CreateMemberTagListsRequestTagsItem {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
