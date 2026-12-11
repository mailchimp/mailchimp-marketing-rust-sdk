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
pub struct CreateFolderFileManagerRequest {
    /// The name of the folder.
    #[serde(default)]
    pub name: String,
}

impl CreateFolderFileManagerRequest {
    pub fn builder() -> CreateFolderFileManagerRequestBuilder {
        <CreateFolderFileManagerRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateFolderFileManagerRequestBuilder {
    name: Option<String>,
}

impl CreateFolderFileManagerRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateFolderFileManagerRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](CreateFolderFileManagerRequestBuilder::name)
    pub fn build(self) -> Result<CreateFolderFileManagerRequest, BuildError> {
        Ok(CreateFolderFileManagerRequest {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
