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
pub struct UpdateTemplateFoldersRequest {
    /// The name of the folder.
    #[serde(default)]
    pub name: String,
}

impl UpdateTemplateFoldersRequest {
    pub fn builder() -> UpdateTemplateFoldersRequestBuilder {
        <UpdateTemplateFoldersRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTemplateFoldersRequestBuilder {
    name: Option<String>,
}

impl UpdateTemplateFoldersRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateTemplateFoldersRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](UpdateTemplateFoldersRequestBuilder::name)
    pub fn build(self) -> Result<UpdateTemplateFoldersRequest, BuildError> {
        Ok(UpdateTemplateFoldersRequest {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
