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
pub struct SurveyQuestionReportOptionsItem {
    /// The count of responses that selected this survey question option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// The ID for this survey question option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The label for this survey question option.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

impl SurveyQuestionReportOptionsItem {
    pub fn builder() -> SurveyQuestionReportOptionsItemBuilder {
        <SurveyQuestionReportOptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SurveyQuestionReportOptionsItemBuilder {
    count: Option<i64>,
    id: Option<String>,
    label: Option<String>,
}

impl SurveyQuestionReportOptionsItemBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SurveyQuestionReportOptionsItem`].
    pub fn build(self) -> Result<SurveyQuestionReportOptionsItem, BuildError> {
        Ok(SurveyQuestionReportOptionsItem {
            count: self.count,
            id: self.id,
            label: self.label,
        })
    }
}
