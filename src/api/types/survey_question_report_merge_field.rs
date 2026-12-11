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

/// A [merge field](https://mailchimp.com/developer/marketing/docs/merge-fields/) for an audience.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SurveyQuestionReportMergeField {
    /// An unchanging id for the merge field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// The [label](https://mailchimp.com/developer/marketing/docs/merge-fields/#structure) for the merge field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The [type](https://mailchimp.com/developer/marketing/docs/merge-fields/#structure) for the merge field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<SurveyQuestionReportMergeFieldType>,
}

impl SurveyQuestionReportMergeField {
    pub fn builder() -> SurveyQuestionReportMergeFieldBuilder {
        <SurveyQuestionReportMergeFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SurveyQuestionReportMergeFieldBuilder {
    id: Option<i64>,
    label: Option<String>,
    r#type: Option<SurveyQuestionReportMergeFieldType>,
}

impl SurveyQuestionReportMergeFieldBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: SurveyQuestionReportMergeFieldType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SurveyQuestionReportMergeField`].
    pub fn build(self) -> Result<SurveyQuestionReportMergeField, BuildError> {
        Ok(SurveyQuestionReportMergeField {
            id: self.id,
            label: self.label,
            r#type: self.r#type,
        })
    }
}
