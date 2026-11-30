# ADR-001: Stack Tecnológico de Aplicación y Servidor

* **Estado:** Aceptada
* **Fecha:** 2026-10-04
* **Decisores:** Equipo Avengadores

## Contexto
Se requiere una aplicación local-first multiplataforma (Windows, Linux, Android) con aritmética financiera exacta (`INV-01`, `INV-03`) y un servidor colaborativo ligero.

## Decisión
* **Aplicación de escritorio/móvil:** **Tauri 2** con núcleo en **Rust** (`rust_decimal` para dinero, `rusqlite` síncrono para SQLite embebido, `thiserror` para errores) e interfaz estática en **React + TypeScript + Vite**.
* **Servidor colaborativo:** **Rust + Axum** con `tokio`, `jsonwebtoken` (`HS256`) y `argon2`.

## Alternativas consideradas
* **Tauri + TypeScript únicamente:** Descartada por requerir disciplina manual en `decimal.js` y `eslint-plugin-boundaries` frente a las garantías en tiempo de compilación de Rust.
* **Electron / Python / Go:** Rechazados por restricciones de la Guía Técnica (Sección 1.1).

## Consecuencias
* Un único lenguaje (Rust) en dominio, aplicación, infraestructura local y servidor.
* Curva de aprendizaje inicial en Axum/async, compensada por seguridad de tipos y bajo consumo de recursos.
