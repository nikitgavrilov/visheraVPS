// store/slices/reconnect.slice.ts
import { createSlice, PayloadAction } from "@reduxjs/toolkit"

interface ReconnectState {
  shouldReconnect: boolean
}

const initialState: ReconnectState = {
  shouldReconnect: false,
}

export const reconnectSlice = createSlice({
  name: "reconnect",
  initialState,
  reducers: {
    triggerReconnect: state => {
      state.shouldReconnect = true
    },
    resetReconnect: state => {
      state.shouldReconnect = false
    },
  },
})

export const { triggerReconnect, resetReconnect } = reconnectSlice.actions
export default reconnectSlice.reducer
