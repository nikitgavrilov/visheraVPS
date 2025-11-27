// src/store/slices/system.slice.ts

import { createSlice, PayloadAction } from "@reduxjs/toolkit"

interface SystemState {
  isUpdating: boolean
}

const initialState: SystemState = {
  isUpdating: false,
}

const systemSlice = createSlice({
  name: "system",
  initialState,
  reducers: {
    setIsUpdating(state, action: PayloadAction<boolean>) {
      state.isUpdating = action.payload
    },
  },
})

export const { setIsUpdating } = systemSlice.actions
export default systemSlice.reducer
