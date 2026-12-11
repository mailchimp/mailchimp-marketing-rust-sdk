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
pub struct UpdateStoreProductImageEcommerceRequest {
    /// A unique identifier for the product image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The URL for a product image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The list of product variants using the image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant_ids: Option<Vec<UpdateStoreProductImageEcommerceRequestVariantIdsItem>>,
}

impl UpdateStoreProductImageEcommerceRequest {
    pub fn builder() -> UpdateStoreProductImageEcommerceRequestBuilder {
        <UpdateStoreProductImageEcommerceRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateStoreProductImageEcommerceRequestBuilder {
    id: Option<String>,
    url: Option<String>,
    variant_ids: Option<Vec<UpdateStoreProductImageEcommerceRequestVariantIdsItem>>,
}

impl UpdateStoreProductImageEcommerceRequestBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn variant_ids(
        mut self,
        value: Vec<UpdateStoreProductImageEcommerceRequestVariantIdsItem>,
    ) -> Self {
        self.variant_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateStoreProductImageEcommerceRequest`].
    pub fn build(self) -> Result<UpdateStoreProductImageEcommerceRequest, BuildError> {
        Ok(UpdateStoreProductImageEcommerceRequest {
            id: self.id,
            url: self.url,
            variant_ids: self.variant_ids,
        })
    }
}
