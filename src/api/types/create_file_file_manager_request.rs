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
pub struct CreateFileFileManagerRequest {
    /// The base64-encoded contents of the file.
    #[serde(default)]
    pub file_data: String,
    /// The id of the folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_id: Option<i64>,
    /// The name of the file.
    #[serde(default)]
    pub name: String,
}

impl CreateFileFileManagerRequest {
    pub fn builder() -> CreateFileFileManagerRequestBuilder {
        <CreateFileFileManagerRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateFileFileManagerRequestBuilder {
    file_data: Option<String>,
    folder_id: Option<i64>,
    name: Option<String>,
}

impl CreateFileFileManagerRequestBuilder {
    pub fn file_data(mut self, value: impl Into<String>) -> Self {
        self.file_data = Some(value.into());
        self
    }

    pub fn folder_id(mut self, value: i64) -> Self {
        self.folder_id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateFileFileManagerRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`file_data`](CreateFileFileManagerRequestBuilder::file_data)
    /// - [`name`](CreateFileFileManagerRequestBuilder::name)
    pub fn build(self) -> Result<CreateFileFileManagerRequest, BuildError> {
        Ok(CreateFileFileManagerRequest {
            file_data: self
                .file_data
                .ok_or_else(|| BuildError::missing_field("file_data"))?,
            folder_id: self.folder_id,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
