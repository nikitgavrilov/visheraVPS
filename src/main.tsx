import "./config/i18n.config"
import React from "react"
import ReactDOM from "react-dom/client"
import { BrowserRouter } from "react-router-dom"
import { Provider } from "react-redux"
import { SnackbarProvider } from "notistack" // <--- Импорт
import RoutesApp from "./routes/RoutesApp"
import "./styles.scss"
import "./variables.scss"
import { store } from "./store/store"

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <BrowserRouter>
      <Provider store={store}>
        {/* Оборачиваем RoutesApp, чтобы хук useSnackbar был доступен внутри */}
        {/* maxSnack - максимальное кол-во уведомлений в стеке */}
        <SnackbarProvider 
          maxSnack={3} 
          anchorOrigin={{ vertical: "top", horizontal: "right" }}
          preventDuplicate
        >
          <RoutesApp />
        </SnackbarProvider>
      </Provider>
    </BrowserRouter>
  </React.StrictMode>
)