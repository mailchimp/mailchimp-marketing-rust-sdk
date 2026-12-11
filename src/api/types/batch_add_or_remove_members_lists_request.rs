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
pub struct BatchAddOrRemoveMembersListsRequest {
    /// An array of emails to be used for a static segment. Any emails provided that are not present on the list will be ignored. A maximum of 500 members can be sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members_to_add: Option<Vec<String>>,
    /// An array of emails to be used for a static segment. Any emails provided that are not present on the list will be ignored. A maximum of 500 members can be sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members_to_remove: Option<Vec<String>>,
}

impl BatchAddOrRemoveMembersListsRequest {
    pub fn builder() -> BatchAddOrRemoveMembersListsRequestBuilder {
        <BatchAddOrRemoveMembersListsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BatchAddOrRemoveMembersListsRequestBuilder {
    members_to_add: Option<Vec<String>>,
    members_to_remove: Option<Vec<String>>,
}

impl BatchAddOrRemoveMembersListsRequestBuilder {
    pub fn members_to_add(mut self, value: Vec<String>) -> Self {
        self.members_to_add = Some(value);
        self
    }

    pub fn members_to_remove(mut self, value: Vec<String>) -> Self {
        self.members_to_remove = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BatchAddOrRemoveMembersListsRequest`].
    pub fn build(self) -> Result<BatchAddOrRemoveMembersListsRequest, BuildError> {
        Ok(BatchAddOrRemoveMembersListsRequest {
            members_to_add: self.members_to_add,
            members_to_remove: self.members_to_remove,
        })
    }
}
