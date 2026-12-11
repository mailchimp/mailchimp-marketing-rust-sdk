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
pub struct LandingPageReportSignupTagsItem {
    /// The unique id for the tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_id: Option<i64>,
    /// The name of the tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_name: Option<String>,
}

impl LandingPageReportSignupTagsItem {
    pub fn builder() -> LandingPageReportSignupTagsItemBuilder {
        <LandingPageReportSignupTagsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LandingPageReportSignupTagsItemBuilder {
    tag_id: Option<i64>,
    tag_name: Option<String>,
}

impl LandingPageReportSignupTagsItemBuilder {
    pub fn tag_id(mut self, value: i64) -> Self {
        self.tag_id = Some(value);
        self
    }

    pub fn tag_name(mut self, value: impl Into<String>) -> Self {
        self.tag_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LandingPageReportSignupTagsItem`].
    pub fn build(self) -> Result<LandingPageReportSignupTagsItem, BuildError> {
        Ok(LandingPageReportSignupTagsItem {
            tag_id: self.tag_id,
            tag_name: self.tag_name,
        })
    }
}
