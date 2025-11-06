import "./config/i18n.config"
import React from "react"
import ReactDOM from "react-dom/client"
import { BrowserRouter } from "react-router-dom"
import RoutesApp from "./routes/RoutesApp"
import "./styles.scss"
import "./variables.scss"
import { Provider } from "react-redux"
import { store } from "./store/store"

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <BrowserRouter>
      <Provider store={store}>
        <RoutesApp />
      </Provider>
    </BrowserRouter>
  </React.StrictMode>
)
