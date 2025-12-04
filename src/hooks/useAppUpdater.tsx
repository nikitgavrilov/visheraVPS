// C:\Projects\current\Vishera\src\hooks\useAppUpdater.tsx

import { useEffect, useRef } from "react"
import { check } from "@tauri-apps/plugin-updater"
import { relaunch } from "@tauri-apps/plugin-process"
import { useSnackbar, SnackbarKey } from "notistack"
import { useTranslation } from "react-i18next"
import { useAppDispatch, useAppSelector } from "../store/hooks"
import { setIsUpdating } from "../store/slices/system.slice"
import { setConnectionStatus } from "../store/slices/connection.slice"
import { disconnect } from "../config/tauri.commands.config"
import styles from "../components/UI/Notification/Notification.module.scss"

// Простая SVG иконка "Download/Update" (замена эмодзи)
const DownloadIcon = () => (
  <svg
    width="14"
    height="14"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth="3"
    strokeLinecap="round"
    strokeLinejoin="round"
  >
    <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
    <polyline points="7 10 12 15 17 10"></polyline>
    <line
      x1="12"
      y1="15"
      x2="12"
      y2="3"
    ></line>
  </svg>
)

export const useAppUpdater = () => {
  const { enqueueSnackbar, closeSnackbar } = useSnackbar()
  const { t } = useTranslation()
  const dispatch = useAppDispatch()

  // Получаем глобальное состояние обновления, чтобы блокировать кнопку
  const isUpdating = useAppSelector(state => state.system.isUpdating)

  const checkedRef = useRef(false)

  useEffect(() => {
    if (checkedRef.current) return
    checkedRef.current = true

    const checkForUpdates = async () => {
      try {
        console.log("🔄 Checking for updates...")
        const update = await check()

        if (update && update.available) {
          console.log(`✨ Update available: ${update.version}`)

          // Формируем блок с кнопками
          const action = (key: SnackbarKey) => (
            <div className={styles.actionContainer}>
              <button
                className={styles.updateButton}
                onClick={async () => {
                  try {
                    // 1. БЛОКИРУЕМ ИНТЕРФЕЙС ГЛОБАЛЬНО
                    dispatch(setIsUpdating(true))

                    // Закрываем уведомление, так как появится оверлей
                    closeSnackbar(key)

                    // 2. ПРИНУДИТЕЛЬНЫЙ РАЗРЫВ СОЕДИНЕНИЯ
                    // Это необходимо, чтобы освободить процесс sing-box/exe перед обновлением
                    console.log("🔌 Stopping connection before update...")
                    try {
                      await disconnect()
                      // Обновляем статус в Redux для консистентности (хоть интерфейс и перекрыт)
                      dispatch(setConnectionStatus({ connected: false, running: true }))
                    } catch (disconnectError) {
                      // Если уже отключено или ошибка, просто логируем и продолжаем обновление
                      console.warn("⚠️ Disconnect attempt failed (ignoring):", disconnectError)
                    }

                    // 3. ЗАГРУЗКА И УСТАНОВКА
                    console.log("Starting download...")
                    await update.downloadAndInstall((event: any) => {
                      switch (event.event) {
                        case "Started":
                          console.log(`Download started: ${event.data.contentLength} bytes`)
                          break
                        case "Progress":
                          console.log(`Downloaded chunk: ${event.data.chunkLength}`)
                          break
                        case "Finished":
                          console.log("Download finished")
                          break
                      }
                    })

                    await relaunch()
                  } catch (e) {
                    console.error("Update failed", e)
                    // Разблокируем интерфейс в случае ошибки
                    dispatch(setIsUpdating(false))

                    // Уведомление об ошибке
                    enqueueSnackbar(t("updateFailed"), {
                      variant: "error",
                      anchorOrigin: { vertical: "bottom", horizontal: "center" },
                    })
                  }
                }}
                disabled={isUpdating}
              >
                {t("updateNow")}
              </button>

              <button
                className={styles.dismissButton}
                onClick={() => closeSnackbar(key)}
              >
                {t("later")}
              </button>
            </div>
          )

          // Показываем главное уведомление
          enqueueSnackbar(
            <div className={styles.messageContainer}>
              <div className={styles.icon}>
                <DownloadIcon />
              </div>
              <div style={{ display: "flex", flexDirection: "column" }}>
                <span style={{ fontWeight: 600 }}>{`v${update.version}`}</span>
                <span style={{ fontSize: "0.75em", opacity: 0.8 }}>{t("newVersionAvailable")}</span>
              </div>
            </div>,
            {
              variant: "default",
              persist: true,
              anchorOrigin: { vertical: "bottom", horizontal: "center" },
              action,
              className: styles.updaterSnackbar,
            }
          )
        }
      } catch (error) {
        console.error("Failed to check for updates:", error)
      }
    }

    setTimeout(checkForUpdates, 3000)
  }, [enqueueSnackbar, closeSnackbar, t, isUpdating, dispatch])
}
