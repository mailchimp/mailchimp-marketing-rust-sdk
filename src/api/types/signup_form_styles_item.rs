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

/// Collection of Element style for List Signup Forms.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SignupFormStylesItem {
    /// A collection of options for a selector.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<SignupFormStylesItemOptionsItem>>,
    /// A string that identifies the element selector.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<SignupFormStylesItemSelector>,
}

impl SignupFormStylesItem {
    pub fn builder() -> SignupFormStylesItemBuilder {
        <SignupFormStylesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SignupFormStylesItemBuilder {
    options: Option<Vec<SignupFormStylesItemOptionsItem>>,
    selector: Option<SignupFormStylesItemSelector>,
}

impl SignupFormStylesItemBuilder {
    pub fn options(mut self, value: Vec<SignupFormStylesItemOptionsItem>) -> Self {
        self.options = Some(value);
        self
    }

    pub fn selector(mut self, value: SignupFormStylesItemSelector) -> Self {
        self.selector = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SignupFormStylesItem`].
    pub fn build(self) -> Result<SignupFormStylesItem, BuildError> {
        Ok(SignupFormStylesItem {
            options: self.options,
            selector: self.selector,
        })
    }
}
