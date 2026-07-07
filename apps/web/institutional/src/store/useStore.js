import { createContext, useContext, useReducer, useCallback } from "react";

const initialState = {
  activePage: "/",
  sidebarCollapsed: false,
  commandPaletteOpen: false,
  notificationsOpen: false,
  selectedCurrencyPair: "USD/KES",
  tradeSide: "buy",
  analyticsRange: "30d",
  complianceFilter: "all",
  adminTab: "users",
};

function reducer(state, action) {
  switch (action.type) {
    case "SET_PAGE":
      return { ...state, activePage: action.payload };
    case "TOGGLE_SIDEBAR":
      return { ...state, sidebarCollapsed: !state.sidebarCollapsed };
    case "TOGGLE_COMMAND_PALETTE":
      return { ...state, commandPaletteOpen: !state.commandPaletteOpen };
    case "TOGGLE_NOTIFICATIONS":
      return { ...state, notificationsOpen: !state.notificationsOpen };
    case "SET_CURRENCY_PAIR":
      return { ...state, selectedCurrencyPair: action.payload };
    case "SET_TRADE_SIDE":
      return { ...state, tradeSide: action.payload };
    case "SET_ANALYTICS_RANGE":
      return { ...state, analyticsRange: action.payload };
    case "SET_COMPLIANCE_FILTER":
      return { ...state, complianceFilter: action.payload };
    case "SET_ADMIN_TAB":
      return { ...state, adminTab: action.payload };
    default:
      return state;
  }
}

const StoreContext = createContext(null);

export function StoreProvider({ children }) {
  const [state, dispatch] = useReducer(reducer, initialState);

  const actions = {
    setPage: useCallback((page) => dispatch({ type: "SET_PAGE", payload: page }), []),
    toggleSidebar: useCallback(() => dispatch({ type: "TOGGLE_SIDEBAR" }), []),
    toggleCommandPalette: useCallback(() => dispatch({ type: "TOGGLE_COMMAND_PALETTE" }), []),
    toggleNotifications: useCallback(() => dispatch({ type: "TOGGLE_NOTIFICATIONS" }), []),
    setCurrencyPair: useCallback((pair) => dispatch({ type: "SET_CURRENCY_PAIR", payload: pair }), []),
    setTradeSide: useCallback((side) => dispatch({ type: "SET_TRADE_SIDE", payload: side }), []),
    setAnalyticsRange: useCallback((range) => dispatch({ type: "SET_ANALYTICS_RANGE", payload: range }), []),
    setComplianceFilter: useCallback((filter) => dispatch({ type: "SET_COMPLIANCE_FILTER", payload: filter }), []),
    setAdminTab: useCallback((tab) => dispatch({ type: "SET_ADMIN_TAB", payload: tab }), []),
  };

  return (
    <StoreContext.Provider value={{ state, ...actions }}>
      {children}
    </StoreContext.Provider>
  );
}

export function useStore() {
  const context = useContext(StoreContext);
  if (!context) throw new Error("useStore must be used within StoreProvider");
  return context;
}
