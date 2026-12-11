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
pub struct BatchAddOrRemoveMembersListsResponseErrorsItem {
    /// Email addresses added to the static segment or removed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_addresses: Option<Vec<String>>,
    /// The error message indicating why the email addresses could not be added or updated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl BatchAddOrRemoveMembersListsResponseErrorsItem {
    pub fn builder() -> BatchAddOrRemoveMembersListsResponseErrorsItemBuilder {
        <BatchAddOrRemoveMembersListsResponseErrorsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BatchAddOrRemoveMembersListsResponseErrorsItemBuilder {
    email_addresses: Option<Vec<String>>,
    error: Option<String>,
}

impl BatchAddOrRemoveMembersListsResponseErrorsItemBuilder {
    pub fn email_addresses(mut self, value: Vec<String>) -> Self {
        self.email_addresses = Some(value);
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BatchAddOrRemoveMembersListsResponseErrorsItem`].
    pub fn build(self) -> Result<BatchAddOrRemoveMembersListsResponseErrorsItem, BuildError> {
        Ok(BatchAddOrRemoveMembersListsResponseErrorsItem {
            email_addresses: self.email_addresses,
            error: self.error,
        })
    }
}
