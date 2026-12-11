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
pub struct SurveySectionRequestQuestionOptionsItem {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub value: String,
}

impl SurveySectionRequestQuestionOptionsItem {
    pub fn builder() -> SurveySectionRequestQuestionOptionsItemBuilder {
        <SurveySectionRequestQuestionOptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SurveySectionRequestQuestionOptionsItemBuilder {
    label: Option<String>,
    value: Option<String>,
}

impl SurveySectionRequestQuestionOptionsItemBuilder {
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SurveySectionRequestQuestionOptionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`label`](SurveySectionRequestQuestionOptionsItemBuilder::label)
    /// - [`value`](SurveySectionRequestQuestionOptionsItemBuilder::value)
    pub fn build(self) -> Result<SurveySectionRequestQuestionOptionsItem, BuildError> {
        Ok(SurveySectionRequestQuestionOptionsItem {
            label: self
                .label
                .ok_or_else(|| BuildError::missing_field("label"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
