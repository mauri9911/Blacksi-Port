# third_party

`viper-blacksi.patch`: los cambios de Blacksi Port a [VIper](https://github.com/viper-community/viper)
(GPL-3.0-or-later), sobre la revisión `4d25e17`:

- `viper::net::Udp`: UDP por 127.0.0.1 para los mods (el runtime solo deja que el juego hable con la
  propia PC). Usa las funciones de Winsock que importa el juego (por ordinal) como imports opcionales,
  sin cambiar el ABI de VIper.
- `viper-mods.exe`: arma `<juego>.viper` con todos los mods de la carpeta `mods`.

Para compilar los mods (`mods/blacksi-mp`, que apunta a `../../../viper`):

```
git clone https://github.com/viper-community/viper
cd viper && git checkout 4d25e17 && git apply ../foxhound/third_party/viper-blacksi.patch
```
