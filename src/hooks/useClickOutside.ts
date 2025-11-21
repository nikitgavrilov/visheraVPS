import { useEffect, RefObject } from "react"

// Добавляем <T extends HTMLElement = HTMLElement>, чтобы поддерживать и Div, и Ul и другие элементы
// Указываем в RefObject типа T | null, чтобы TypeScript разрешал передавать ref, инициализированный null
export const useClickOutside = <T extends HTMLElement = HTMLElement>(
  ref: RefObject<T | null>,
  handler: () => void
) => {
  useEffect(() => {
    const listener = (event: MouseEvent | TouchEvent) => {
      const el = ref?.current

      // Если элемента нет (он null) или клик был ВНУТРИ элемента — ничего не делаем
      if (!el || el.contains(event.target as Node)) {
        return
      }

      // Иначе вызываем обработчик (закрытие)
      handler()
    }

    document.addEventListener("mousedown", listener)
    document.addEventListener("touchstart", listener)

    return () => {
      document.removeEventListener("mousedown", listener)
      document.removeEventListener("touchstart", listener)
    }
  }, [ref, handler])
}
