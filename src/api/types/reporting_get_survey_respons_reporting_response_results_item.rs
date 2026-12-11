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

/// A single question and the response to that question.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSurveyResponsReportingResponseResultsItem {
    /// The answer to this survey question.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,
    /// The survey question.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// The unique ID for this question.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question_id: Option<String>,
    /// The type of question this is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question_type: Option<GetSurveyResponsReportingResponseResultsItemQuestionType>,
}

impl GetSurveyResponsReportingResponseResultsItem {
    pub fn builder() -> GetSurveyResponsReportingResponseResultsItemBuilder {
        <GetSurveyResponsReportingResponseResultsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSurveyResponsReportingResponseResultsItemBuilder {
    answer: Option<String>,
    query: Option<String>,
    question_id: Option<String>,
    question_type: Option<GetSurveyResponsReportingResponseResultsItemQuestionType>,
}

impl GetSurveyResponsReportingResponseResultsItemBuilder {
    pub fn answer(mut self, value: impl Into<String>) -> Self {
        self.answer = Some(value.into());
        self
    }

    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    pub fn question_id(mut self, value: impl Into<String>) -> Self {
        self.question_id = Some(value.into());
        self
    }

    pub fn question_type(
        mut self,
        value: GetSurveyResponsReportingResponseResultsItemQuestionType,
    ) -> Self {
        self.question_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetSurveyResponsReportingResponseResultsItem`].
    pub fn build(self) -> Result<GetSurveyResponsReportingResponseResultsItem, BuildError> {
        Ok(GetSurveyResponsReportingResponseResultsItem {
            answer: self.answer,
            query: self.query,
            question_id: self.question_id,
            question_type: self.question_type,
        })
    }
}
