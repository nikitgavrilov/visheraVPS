// C:\Projects\current\Vishera\src\store\slices\subscription.slice.ts

import { createSlice, PayloadAction } from "@reduxjs/toolkit"

// 1. Объявляем расширенный интерфейс
export interface SubscriptionStateData {
  status: string
  startDate: string // <--- Это поле обязательно для исправления ошибки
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
    resetSubscription(state) {
      state.data = null
      state.loading = true
      state.error = null
    },
  },
})

export const {
  setSubscriptionData,
  setSubscriptionLoading,
  setSubscriptionError,
  resetSubscription,
} = subscriptionSlice.actions

export default subscriptionSlice.reducer
