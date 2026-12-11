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

/// Query parameters for list-facebook-ad-ecommerce-product-activity
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListFacebookAdEcommerceProductActivityQueryRequest {
    /// A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation.
    #[serde(default)]
    pub fields: Vec<Option<String>>,
    /// A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation.
    #[serde(default)]
    pub exclude_fields: Vec<Option<String>>,
    /// The number of records to return. Default value is 10. Maximum value is 1000
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Returns files sorted by the specified field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_field: Option<ListFacebookAdEcommerceProductActivityReportingRequestSortField>,
}

impl ListFacebookAdEcommerceProductActivityQueryRequest {
    pub fn builder() -> ListFacebookAdEcommerceProductActivityQueryRequestBuilder {
        <ListFacebookAdEcommerceProductActivityQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListFacebookAdEcommerceProductActivityQueryRequestBuilder {
    fields: Option<Vec<Option<String>>>,
    exclude_fields: Option<Vec<Option<String>>>,
    count: Option<i64>,
    offset: Option<i64>,
    sort_field: Option<ListFacebookAdEcommerceProductActivityReportingRequestSortField>,
}

impl ListFacebookAdEcommerceProductActivityQueryRequestBuilder {
    pub fn fields(mut self, value: Vec<Option<String>>) -> Self {
        self.fields = Some(value);
        self
    }

    pub fn exclude_fields(mut self, value: Vec<Option<String>>) -> Self {
        self.exclude_fields = Some(value);
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    pub fn sort_field(
        mut self,
        value: ListFacebookAdEcommerceProductActivityReportingRequestSortField,
    ) -> Self {
        self.sort_field = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListFacebookAdEcommerceProductActivityQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fields`](ListFacebookAdEcommerceProductActivityQueryRequestBuilder::fields)
    /// - [`exclude_fields`](ListFacebookAdEcommerceProductActivityQueryRequestBuilder::exclude_fields)
    pub fn build(self) -> Result<ListFacebookAdEcommerceProductActivityQueryRequest, BuildError> {
        Ok(ListFacebookAdEcommerceProductActivityQueryRequest {
            fields: self
                .fields
                .ok_or_else(|| BuildError::missing_field("fields"))?,
            exclude_fields: self
                .exclude_fields
                .ok_or_else(|| BuildError::missing_field("exclude_fields"))?,
            count: self.count,
            offset: self.offset,
            sort_field: self.sort_field,
        })
    }
}
