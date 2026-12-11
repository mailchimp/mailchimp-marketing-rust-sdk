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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CreateAudienceContactRequestTagsItemName {
    #[serde(default)]
    pub name: String,
    pub status: CreateAudienceContactRequestTagsItemNameStatus,
}

impl CreateAudienceContactRequestTagsItemName {
    pub fn builder() -> CreateAudienceContactRequestTagsItemNameBuilder {
        <CreateAudienceContactRequestTagsItemNameBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAudienceContactRequestTagsItemNameBuilder {
    name: Option<String>,
    status: Option<CreateAudienceContactRequestTagsItemNameStatus>,
}

impl CreateAudienceContactRequestTagsItemNameBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn status(mut self, value: CreateAudienceContactRequestTagsItemNameStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateAudienceContactRequestTagsItemName`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](CreateAudienceContactRequestTagsItemNameBuilder::name)
    /// - [`status`](CreateAudienceContactRequestTagsItemNameBuilder::status)
    pub fn build(self) -> Result<CreateAudienceContactRequestTagsItemName, BuildError> {
        Ok(CreateAudienceContactRequestTagsItemName {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
