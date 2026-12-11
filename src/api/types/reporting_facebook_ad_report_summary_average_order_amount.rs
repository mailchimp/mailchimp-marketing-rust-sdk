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
pub struct ReportingFacebookAdReportSummaryAverageOrderAmount {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_code: Option<String>,
}

impl ReportingFacebookAdReportSummaryAverageOrderAmount {
    pub fn builder() -> ReportingFacebookAdReportSummaryAverageOrderAmountBuilder {
        <ReportingFacebookAdReportSummaryAverageOrderAmountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReportingFacebookAdReportSummaryAverageOrderAmountBuilder {
    amount: Option<f64>,
    currency_code: Option<String>,
}

impl ReportingFacebookAdReportSummaryAverageOrderAmountBuilder {
    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn currency_code(mut self, value: impl Into<String>) -> Self {
        self.currency_code = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ReportingFacebookAdReportSummaryAverageOrderAmount`].
    pub fn build(self) -> Result<ReportingFacebookAdReportSummaryAverageOrderAmount, BuildError> {
        Ok(ReportingFacebookAdReportSummaryAverageOrderAmount {
            amount: self.amount,
            currency_code: self.currency_code,
        })
    }
}
