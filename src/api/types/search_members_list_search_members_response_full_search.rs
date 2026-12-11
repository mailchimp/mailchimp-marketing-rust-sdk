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

/// Partial matches of the provided search query.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListSearchMembersResponseFullSearch {
    /// An array of objects, each representing a specific list member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<ListMembers>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListSearchMembersResponseFullSearch {
    pub fn builder() -> ListSearchMembersResponseFullSearchBuilder {
        <ListSearchMembersResponseFullSearchBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSearchMembersResponseFullSearchBuilder {
    members: Option<Vec<ListMembers>>,
    total_items: Option<i64>,
}

impl ListSearchMembersResponseFullSearchBuilder {
    pub fn members(mut self, value: Vec<ListMembers>) -> Self {
        self.members = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListSearchMembersResponseFullSearch`].
    pub fn build(self) -> Result<ListSearchMembersResponseFullSearch, BuildError> {
        Ok(ListSearchMembersResponseFullSearch {
            members: self.members,
            total_items: self.total_items,
        })
    }
}
