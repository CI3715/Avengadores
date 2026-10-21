# tauri-app — Interfaz de Cuentas Claras (Tauri 2 + Vite + React + TypeScript)

Cómo instalar y ejecutar: ver el `README.md` de la raíz del repositorio (`npm install` y luego `npm run tauri dev` dentro de esta carpeta).

## Organización de `src/`

La siguiente estructura es un **ejemplo** de lo que debería contener cada carpeta a lo largo del proyecto. Muchos de estos archivos todavía no existen; se irán creando en cada entrega.

```
src/
├── main.tsx, App.tsx
├── tipos/        moneda, cuenta, movimiento, categoria, errores, ping
├── servicios/    invocar, monedas/cuentas/movimientos/categoriasServicio, servidorServicio
├── hooks/        usePing, useMonedas, useCuentas, useDetalleCuenta, useCategorias
├── componentes/
│   ├── layout/   SideBar, SideBarButton, MainPage, layout.css
│   └── comunes/  Boton, CampoFormulario, MensajeError, EstadoVacio, Modal
├── pantallas/
│   ├── mis-cuentas/      MisCuentasPantalla, ListaCuentas, TarjetaCuenta, SubtotalesMoneda, FormularioNuevaCuenta
│   ├── detalle-cuenta/   DetalleCuentaPantalla, ComposicionSaldo, ListaMovimientos, FilaMovimiento, FormularioMovimiento, FormularioCorreccion
│   ├── categorias/       FormularioNuevaCategoria
│   └── estado-servidor/  EstadoServidorPantalla
├── utilidades/   fechas.ts
└── estilos/      global.css, variables.css
```

### Archivos de la raíz

- **`main.tsx`**: punto de entrada de React. Monta `<App />` y carga los estilos globales. No lleva lógica.
- **`App.tsx`**: componente raíz. Arma el layout (barra lateral + área principal) y decide qué pantalla se muestra usando estado local.

### Qué va en cada carpeta

**`tipos/`**
Archivos `.ts` que solo contienen `interface` y `type`, por ejemplo `cuenta.ts` o `movimiento.ts`. Describen la forma de los datos que llegan desde Rust y los que se le envían. Son una copia de los DTOs de `crates/aplicacion/src/dtos.rs`, así que si un DTO cambia en Rust hay que actualizarlo aquí también. Los montos de dinero se tipan como `string`, nunca como `number`.

**`servicios/`**
Archivos `.ts` con funciones sin estado, por ejemplo `cuentasServicio.ts`. Es el **único lugar donde se llama a `invoke('comando')`** de Tauri (y a la red, solo para el ping al servidor). Cada función llama a un comando y devuelve su resultado ya tipado. Aquí no se usa React ni se escriben reglas de negocio.

**`hooks/`**
Archivos `.ts` con hooks de React, cuyo nombre siempre empieza por `use`, por ejemplo `useCuentas.ts`. Manejan el estado de una pantalla: llaman a los servicios y le entregan al componente los datos, si está cargando, si hubo un error y las acciones disponibles (crear, recargar, etc.).

**`componentes/layout/`**
Archivos `.tsx` con su `.css`. Contiene el esqueleto de la app que siempre está visible: la barra lateral, sus botones y el área principal donde se muestran las pantallas.

**`componentes/comunes/`**
Archivos `.tsx` reutilizables, por ejemplo `Boton.tsx` o `Modal.tsx`. Son piezas genéricas que usan varias pantallas: botones, campos de formulario, ventanas modales, mensajes de error y mensajes de lista vacía. Reciben todo lo que necesitan por props y no saben nada de cuentas ni movimientos.

**`pantallas/`**
Una subcarpeta por cada pantalla de la app, con sus `.tsx` y `.css`. Dentro de cada subcarpeta van la pantalla principal y los componentes que solo esa pantalla usa:

- `mis-cuentas/` (Entrega 2): lista de cuentas, subtotales por moneda y formulario de nueva cuenta.
- `detalle-cuenta/` (Entrega 3): saldo y su composición, lista de movimientos, registrar gasto o ingreso y corregir movimientos.
- `categorias/` (Entrega 3): crear categorías personalizadas.
- `estado-servidor/` (Entrega 1): verificar la conexión con el servidor (ping).

**`utilidades/`**
Archivos `.ts` con funciones pequeñas y puras de presentación, por ejemplo `fechas.ts`, para mostrar fechas en formato local. **Aquí no van cálculos de dinero ni validaciones**: eso lo hace el núcleo en Rust.

**`estilos/`**
Archivos `.css` que aplican a toda la app: el reset, la tipografía y las variables de colores y medidas. Los estilos propios de un componente van en un `.css` junto a ese componente, no aquí.

**`assets/`**
Imágenes e íconos (`.svg`, `.png`) que se importan desde los componentes.

> Las carpetas que aún no tienen archivos llevan un `.gitkeep` para que git las conserve; se puede borrar en cuanto la carpeta tenga su primer archivo.


## IDE recomendado

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
