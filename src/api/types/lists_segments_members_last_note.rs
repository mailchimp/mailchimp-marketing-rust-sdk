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

/// The most recent Note added about this member.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListsSegmentsMembersLastNote {
    /// The date and time the note was created in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub created_at: Option<DateTime<FixedOffset>>,
    /// The author of the note.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    /// The content of the note.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The note id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_id: Option<i64>,
}

impl ListsSegmentsMembersLastNote {
    pub fn builder() -> ListsSegmentsMembersLastNoteBuilder {
        <ListsSegmentsMembersLastNoteBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListsSegmentsMembersLastNoteBuilder {
    created_at: Option<DateTime<FixedOffset>>,
    created_by: Option<String>,
    note: Option<String>,
    note_id: Option<i64>,
}

impl ListsSegmentsMembersLastNoteBuilder {
    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn created_by(mut self, value: impl Into<String>) -> Self {
        self.created_by = Some(value.into());
        self
    }

    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    pub fn note_id(mut self, value: i64) -> Self {
        self.note_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListsSegmentsMembersLastNote`].
    pub fn build(self) -> Result<ListsSegmentsMembersLastNote, BuildError> {
        Ok(ListsSegmentsMembersLastNote {
            created_at: self.created_at,
            created_by: self.created_by,
            note: self.note,
            note_id: self.note_id,
        })
    }
}
