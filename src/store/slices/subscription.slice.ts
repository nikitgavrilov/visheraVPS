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
  loading: true,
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
    // --- НОВЫЙ ЭКШЕН ---
    resetSubscription(state) {
      state.data = null
      state.loading = true // Важно: ставим true, чтобы Router ждал
      state.error = null
    },
    // -------------------
  },
})

export const {
  setSubscriptionData,
  setSubscriptionLoading,
  setSubscriptionError,
  resetSubscription, // Экспортируем
} = subscriptionSlice.actions

export default subscriptionSlice.reducer
