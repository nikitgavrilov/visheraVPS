// C:\Projects\current\Vishera\src\store\slices\subscription.slice.ts

import { createSlice, PayloadAction } from "@reduxjs/toolkit"

export interface SubscriptionStateData {
  status: string
  date: string
  daysLeft: number
}

interface SubscriptionState {
  data: SubscriptionStateData | null
  loading: boolean
  error: string | null
}

const initialState: SubscriptionState = {
  data: null,
  loading: false,
  error: null,
}

const subscriptionSlice = createSlice({
  name: "subscription",
  initialState,
  reducers: {
    setSubscriptionData(state, action: PayloadAction<SubscriptionStateData>) {
      state.data = action.payload
      state.loading = false
      state.error = null
    },
    setSubscriptionLoading(state, action: PayloadAction<boolean>) {
      state.loading = action.payload
    },
    setSubscriptionError(state, action: PayloadAction<string>) {
      state.error = action.payload
      state.loading = false
    },
  },
})

export const { setSubscriptionData, setSubscriptionLoading, setSubscriptionError } =
  subscriptionSlice.actions
export default subscriptionSlice.reducer
