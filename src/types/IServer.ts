import { ISelectableItem } from "./ISelectableItem"

export interface IServer extends ISelectableItem {
  uri: string
  ping?: number | null
}
