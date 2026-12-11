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
pub struct LandingPageReportEcommerce {
    /// The average order revenue of this landing page.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub average_order_revenue: Option<f64>,
    /// The user's currency code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_code: Option<String>,
    /// The total number of orders associated with this landing page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_orders: Option<i64>,
    /// The total revenue of this landing page.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_revenue: Option<f64>,
}

impl LandingPageReportEcommerce {
    pub fn builder() -> LandingPageReportEcommerceBuilder {
        <LandingPageReportEcommerceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LandingPageReportEcommerceBuilder {
    average_order_revenue: Option<f64>,
    currency_code: Option<String>,
    total_orders: Option<i64>,
    total_revenue: Option<f64>,
}

impl LandingPageReportEcommerceBuilder {
    pub fn average_order_revenue(mut self, value: f64) -> Self {
        self.average_order_revenue = Some(value);
        self
    }

    pub fn currency_code(mut self, value: impl Into<String>) -> Self {
        self.currency_code = Some(value.into());
        self
    }

    pub fn total_orders(mut self, value: i64) -> Self {
        self.total_orders = Some(value);
        self
    }

    pub fn total_revenue(mut self, value: f64) -> Self {
        self.total_revenue = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LandingPageReportEcommerce`].
    pub fn build(self) -> Result<LandingPageReportEcommerce, BuildError> {
        Ok(LandingPageReportEcommerce {
            average_order_revenue: self.average_order_revenue,
            currency_code: self.currency_code,
            total_orders: self.total_orders,
            total_revenue: self.total_revenue,
        })
    }
}
