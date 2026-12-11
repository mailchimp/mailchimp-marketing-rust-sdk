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
pub struct SignupFormStylesItemOptionsItem {
    /// A string that identifies the property.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property: Option<String>,
    /// A string that identifies value of the property.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl SignupFormStylesItemOptionsItem {
    pub fn builder() -> SignupFormStylesItemOptionsItemBuilder {
        <SignupFormStylesItemOptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SignupFormStylesItemOptionsItemBuilder {
    property: Option<String>,
    value: Option<String>,
}

impl SignupFormStylesItemOptionsItemBuilder {
    pub fn property(mut self, value: impl Into<String>) -> Self {
        self.property = Some(value.into());
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SignupFormStylesItemOptionsItem`].
    pub fn build(self) -> Result<SignupFormStylesItemOptionsItem, BuildError> {
        Ok(SignupFormStylesItemOptionsItem {
            property: self.property,
            value: self.value,
        })
    }
}
