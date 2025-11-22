import { useEffect, useState, useRef } from "react"
import { useSnackbar } from "notistack"
// import React removed (не нужен в React 17+, но если TS ругается, можно оставить)
import { check, Update } from "@tauri-apps/plugin-updater"
import { relaunch } from "@tauri-apps/plugin-process"
import UpdateToast from "../components/parts/update/UpdateToast/UpdateToast"

export const useAppUpdater = () => {
  const { enqueueSnackbar } = useSnackbar()
  const [checking, setChecking] = useState(false)
  const isMounted = useRef(false)

  // Функция, которая запускает скачивание и установку
  // Принимает объект update типа Update
  const handleUpdateProcess = async (update: Update) => {
    try {
      
      let downloaded = 0
      let contentLength = 0
      
      await update.downloadAndInstall((event) => {
        switch (event.event) {
          case 'Started':
            contentLength = event.data.contentLength || 0
            console.log(`Started downloading ${contentLength} bytes`)
            break
          case 'Progress':
            downloaded += event.data.chunkLength
            console.log(`Downloaded ${downloaded} bytes`)
            break
          case 'Finished':
            console.log('Download finished')
            break
        }
      })

      // Закрываем уведомление о загрузке и показываем успех
      // Примечание: closeSnackbar можно достать из useSnackbar(), но для краткости просто показываем новое
      // Если нужно закрыть конкретный downloadKey, нужно вызывать closeSnackbar(downloadKey)

      enqueueSnackbar("Update installed! Restarting...", { variant: "success" })
      
      // Даем пользователю секунду прочитать
      await new Promise(r => setTimeout(r, 1500))
      
      await relaunch()
      
    } catch (e) {
      console.error(e)
      enqueueSnackbar("Update failed. Check logs.", { variant: "error" })
    }
  }

  const checkForUpdates = async (silent = false) => {
    if (checking) return
    setChecking(true)

    try {
      // РЕАЛЬНАЯ ПРОВЕРКА ЧЕРЕЗ TAURI
      const update = await check()

      if (update?.available) {
        console.log(`Found update: ${update.version}`)
        
        // Кастомный контент через content callback
        enqueueSnackbar("New version available", {
          persist: true, // Уведомление висит пока не нажмут кнопки
          anchorOrigin: { vertical: "top", horizontal: "right" },
          content: (key) => (
            <UpdateToast
              id={key}
              version={update.version}
              onUpdate={() => handleUpdateProcess(update)}
              onDismiss={() => console.log("User dismissed update")}
            />
          ),
        })
      } else if (!silent) {
        console.log("You have the latest version")
      }
    } catch (e) {
      console.error("Failed to check updates", e)
    } finally {
      setChecking(false)
    }
  }

  useEffect(() => {
    if (!isMounted.current) {
        isMounted.current = true
        // Запускаем тихую проверку (silent=true), чтобы не спамить в консоль "no updates"
        checkForUpdates(true)
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  return {
    checkForUpdates
  }
}