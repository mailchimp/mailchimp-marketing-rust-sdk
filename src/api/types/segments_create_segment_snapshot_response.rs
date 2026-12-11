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

/// A segment snapshot.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateSegmentSnapshotResponse {
    /// The unique ID of the snapshot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The status of the snapshot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CreateSegmentSnapshotResponseStatus>,
}

impl CreateSegmentSnapshotResponse {
    pub fn builder() -> CreateSegmentSnapshotResponseBuilder {
        <CreateSegmentSnapshotResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSegmentSnapshotResponseBuilder {
    id: Option<String>,
    status: Option<CreateSegmentSnapshotResponseStatus>,
}

impl CreateSegmentSnapshotResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn status(mut self, value: CreateSegmentSnapshotResponseStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateSegmentSnapshotResponse`].
    pub fn build(self) -> Result<CreateSegmentSnapshotResponse, BuildError> {
        Ok(CreateSegmentSnapshotResponse {
            id: self.id,
            status: self.status,
        })
    }
}
