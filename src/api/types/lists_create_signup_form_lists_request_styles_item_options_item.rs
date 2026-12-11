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

/// An option for Signup Form Styles.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateSignupFormListsRequestStylesItemOptionsItem {
    /// A string that identifies the property.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property: Option<String>,
    /// A string that identifies value of the property.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl CreateSignupFormListsRequestStylesItemOptionsItem {
    pub fn builder() -> CreateSignupFormListsRequestStylesItemOptionsItemBuilder {
        <CreateSignupFormListsRequestStylesItemOptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSignupFormListsRequestStylesItemOptionsItemBuilder {
    property: Option<String>,
    value: Option<String>,
}

impl CreateSignupFormListsRequestStylesItemOptionsItemBuilder {
    pub fn property(mut self, value: impl Into<String>) -> Self {
        self.property = Some(value.into());
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateSignupFormListsRequestStylesItemOptionsItem`].
    pub fn build(self) -> Result<CreateSignupFormListsRequestStylesItemOptionsItem, BuildError> {
        Ok(CreateSignupFormListsRequestStylesItemOptionsItem {
            property: self.property,
            value: self.value,
        })
    }
}
