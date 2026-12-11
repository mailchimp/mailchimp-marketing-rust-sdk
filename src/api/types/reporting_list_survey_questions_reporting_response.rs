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

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListSurveyQuestionsReportingResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<ListSurveyQuestionsReportingResponseLinksItem>>,
    /// An array of reports for each question on the survey.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub questions: Option<Vec<SurveyQuestionReport>>,
    /// The total number of items matching the query regardless of pagination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl ListSurveyQuestionsReportingResponse {
    pub fn builder() -> ListSurveyQuestionsReportingResponseBuilder {
        <ListSurveyQuestionsReportingResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSurveyQuestionsReportingResponseBuilder {
    links: Option<Vec<ListSurveyQuestionsReportingResponseLinksItem>>,
    questions: Option<Vec<SurveyQuestionReport>>,
    total_items: Option<i64>,
}

impl ListSurveyQuestionsReportingResponseBuilder {
    pub fn links(mut self, value: Vec<ListSurveyQuestionsReportingResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn questions(mut self, value: Vec<SurveyQuestionReport>) -> Self {
        self.questions = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListSurveyQuestionsReportingResponse`].
    pub fn build(self) -> Result<ListSurveyQuestionsReportingResponse, BuildError> {
        Ok(ListSurveyQuestionsReportingResponse {
            links: self.links,
            questions: self.questions,
            total_items: self.total_items,
        })
    }
}
