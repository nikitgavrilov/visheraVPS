// C:\Projects\current\Vishera\src\store\slices\servers.slice.ts

import { createSlice, PayloadAction } from "@reduxjs/toolkit"
import { IServer } from "../../types/IServer"

interface ServersState {
  list: IServer[]
  selectedServerId: string | null
  loading: boolean
}

const initialState: ServersState = {
  list: [],
  selectedServerId: localStorage.getItem("selected-server-id"),
  loading: false,
}

const serversSlice = createSlice({
  name: "servers",
  initialState,
  reducers: {
    setServers(state, action: PayloadAction<IServer[]>) {
      state.list = action.payload
    },
    setServersLoading(state, action: PayloadAction<boolean>) {
      state.loading = action.payload
    },
    setSelectedServerId(state, action: PayloadAction<string>) {
      state.selectedServerId = action.payload
      localStorage.setItem("selected-server-id", action.payload)
    },
  },
})

export const { setServers, setSelectedServerId, setServersLoading } = serversSlice.actions
export default serversSlice.reducer
