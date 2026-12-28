import React from "react";
import ReactDOM from "react-dom/client";
import { initTheme } from "./theme/theme";
import App from "./App";

initTheme();

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
