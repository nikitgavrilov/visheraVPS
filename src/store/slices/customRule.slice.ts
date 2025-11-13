// store/slices/customRule.slice.ts
import { createSlice, PayloadAction } from "@reduxjs/toolkit"

interface CustomRuleState {
  lastUpdated: number | null
  needsReconnect: boolean
}

const initialState: CustomRuleState = {
  lastUpdated: null,
  needsReconnect: false,
}

export const customRuleSlice = createSlice({
  name: "customRule",
  initialState,
  reducers: {
    setCustomRuleUpdated: (state, action: PayloadAction<number>) => {
      state.lastUpdated = action.payload
      state.needsReconnect = true
    },
    clearReconnectFlag: state => {
      state.needsReconnect = false
    },
    resetCustomRuleState: state => {
      state.lastUpdated = null
      state.needsReconnect = false
    },
  },
})

export const { setCustomRuleUpdated, clearReconnectFlag, resetCustomRuleState } =
  customRuleSlice.actions
export default customRuleSlice.reducer
