# El binario se compila antes con cargo (empaquetar.sh): rpmbuild solo coloca
# los archivos, como en bookos-fonts y el explorador.
%global debug_package %{nil}

Name:           bookos-calc
Version:        0.7.0
Release:        1%{?dist}
Summary:        Calculadora GPUI de BookOS
License:        LicenseRef-BookOS
# wgpu abre Vulkan en tiempo de ejecución y el generador no lo ve.
Requires:       vulkan-loader

%description
Calculadora GPUI de BookOS.

%install
install -Dm755 %{raiz}/target/release/bookos-calc %{buildroot}%{_bindir}/bookos-calc
install -Dm644 %{raiz}/data/bookos-calc.desktop %{buildroot}%{_datadir}/applications/bookos-calc.desktop
install -Dm644 %{raiz}/data/bookos-calc.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/bookos-calc.svg
install -Dm644 %{raiz}/data/bookos-calc.png %{buildroot}%{_datadir}/icons/hicolor/512x512/apps/bookos-calc.png

install -Dm644 %{raiz}/LICENSE %{buildroot}%{_licensedir}/%{name}/LICENSE
install -Dm644 %{raiz}/assets/LICENCIA-HEROICONS.txt %{buildroot}%{_licensedir}/%{name}/LICENCIA-HEROICONS.txt

%files
%license %{_licensedir}/%{name}/LICENSE
%license %{_licensedir}/%{name}/LICENCIA-HEROICONS.txt
%{_bindir}/bookos-calc
%{_datadir}/applications/bookos-calc.desktop
%{_datadir}/icons/hicolor/scalable/apps/bookos-calc.svg
%{_datadir}/icons/hicolor/512x512/apps/bookos-calc.png
