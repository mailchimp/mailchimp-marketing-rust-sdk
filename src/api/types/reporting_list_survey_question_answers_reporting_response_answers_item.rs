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

/// The details of a survey question's answer.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListSurveyQuestionAnswersReportingResponseAnswersItem {
    /// Information about the contact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact: Option<ListSurveyQuestionAnswersReportingResponseAnswersItemContact>,
    /// The ID of the answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// If this contact was added to the Mailchimp audience via this survey.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_new_contact: Option<bool>,
    /// The ID of the survey response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_id: Option<String>,
    /// The date and time when the survey response was submitted in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub submitted_at: Option<DateTime<FixedOffset>>,
    /// The raw text answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl ListSurveyQuestionAnswersReportingResponseAnswersItem {
    pub fn builder() -> ListSurveyQuestionAnswersReportingResponseAnswersItemBuilder {
        <ListSurveyQuestionAnswersReportingResponseAnswersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSurveyQuestionAnswersReportingResponseAnswersItemBuilder {
    contact: Option<ListSurveyQuestionAnswersReportingResponseAnswersItemContact>,
    id: Option<String>,
    is_new_contact: Option<bool>,
    response_id: Option<String>,
    submitted_at: Option<DateTime<FixedOffset>>,
    value: Option<String>,
}

impl ListSurveyQuestionAnswersReportingResponseAnswersItemBuilder {
    pub fn contact(
        mut self,
        value: ListSurveyQuestionAnswersReportingResponseAnswersItemContact,
    ) -> Self {
        self.contact = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_new_contact(mut self, value: bool) -> Self {
        self.is_new_contact = Some(value);
        self
    }

    pub fn response_id(mut self, value: impl Into<String>) -> Self {
        self.response_id = Some(value.into());
        self
    }

    pub fn submitted_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.submitted_at = Some(value);
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListSurveyQuestionAnswersReportingResponseAnswersItem`].
    pub fn build(
        self,
    ) -> Result<ListSurveyQuestionAnswersReportingResponseAnswersItem, BuildError> {
        Ok(ListSurveyQuestionAnswersReportingResponseAnswersItem {
            contact: self.contact,
            id: self.id,
            is_new_contact: self.is_new_contact,
            response_id: self.response_id,
            submitted_at: self.submitted_at,
            value: self.value,
        })
    }
}
