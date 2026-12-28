import React from "react";
import ReactDOM from "react-dom/client";
import { initTheme } from "../theme/theme";
import { OnboardingApp } from "./OnboardingApp";
import "../settings.css";

initTheme();

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <OnboardingApp />
  </React.StrictMode>,
);
