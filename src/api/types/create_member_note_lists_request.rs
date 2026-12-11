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
pub struct CreateMemberNoteListsRequest {
    /// The content of the note. Note length is limited to 1,000 characters.
    #[serde(default)]
    pub note: String,
}

impl CreateMemberNoteListsRequest {
    pub fn builder() -> CreateMemberNoteListsRequestBuilder {
        <CreateMemberNoteListsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateMemberNoteListsRequestBuilder {
    note: Option<String>,
}

impl CreateMemberNoteListsRequestBuilder {
    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateMemberNoteListsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`note`](CreateMemberNoteListsRequestBuilder::note)
    pub fn build(self) -> Result<CreateMemberNoteListsRequest, BuildError> {
        Ok(CreateMemberNoteListsRequest {
            note: self.note.ok_or_else(|| BuildError::missing_field("note"))?,
        })
    }
}
