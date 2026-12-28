[English](README.en.md) · [Română](README.ro.md)

# Глина: тёмная тема для WinRust

Почти чёрный фон, серые панели, терракотовый акцент. Цвета взяты из тёмного оформления приложения Claude. Это любительская тема, с Anthropic и авторами WinRust она не связана.

![Цвета темы](palette.svg)

## Как поставить

1. Скопируйте код целиком:

   ```text
   WINRUST-LOOK-1:0JPQu9C40L3QsAlub3JtYWwJMTAwCWJnPTE5MTkxOTtsaW5lPTMwMzAzMDtob3Zlcj0yQTJBMkE7YWN0aXZlPTQwNDA0MDthY2NlbnQ9RDk3NzU3O3RleHQ9RUZFRkVGO2RpbT05QzlDOUM7
   ```

2. Откройте настройки панели WinRust, раздел «Сохранённые виды».
3. Нажмите «Импортировать вид из кода», вставьте код и нажмите Enter.
4. Выберите «Глина» в списке.
5. В «Параметрах» WinRust откройте «Персонализация» и выключите «Фон «Аврора»», иначе окно «Параметров» останется с цветными разводами вместо ровного серого.

Чтобы вернуться назад, перед выбором нажмите «Запомнить то, что сейчас на экране»: ваш прежний вид останется в том же списке.

Тема меняет цвета панели, меню «Пуск», настроек и других программ WinRust. Программы, которым вы выбрали отдельный стиль, и сама Windows останутся как были. Собирать ничего не нужно. Разноцветные значки разделов в «Параметрах» и значки программ не перекрашиваются.

## Плавающий док

Код выше ставит обычную панель. Если у вас панель «Плавающий док», возьмите этот:

```text
WINRUST-LOOK-1:0JPQu9C40L3QsCwg0L_Qu9Cw0LLQsNGO0YnQuNC5INC00L7Quglkb2NrCTEwMAliZz0xOTE5MTk7bGluZT0zMDMwMzA7aG92ZXI9MkEyQTJBO2FjdGl2ZT00MDQwNDA7YWNjZW50PUQ5Nzc1Nzt0ZXh0PUVGRUZFRjtkaW09OUM5QzlDOw
```

## Зелёный акцент

Та же тема с зелёным вместо терракотового:

```text
WINRUST-LOOK-1:0JPQu9C40L3QsCwg0LfQtdC70ZHQvdGL0Lkg0LDQutGG0LXQvdGCCW5vcm1hbAkxMDAJYmc9MTkxOTE5O2xpbmU9MzAzMDMwO2hvdmVyPTJBMkEyQTthY3RpdmU9NDA0MDQwO2FjY2VudD0zM0I5M0I7dGV4dD1FRkVGRUY7ZGltPTlDOUM5Qzs
```

Все три вида сразу лежат в файле [clay.txt](clay.txt), их можно добавить кнопкой «Добавить виды из файла…».

## Цвета

| Роль | Цвет |
|---|---|
| Фон | `#191919` |
| Линии | `#303030` |
| Наведение | `#2A2A2A` |
| Нажатие и выбор | `#404040` |
| Акцент | `#D97757` или `#33B93B` |
| Текст | `#EFEFEF` |
| Второстепенный текст | `#9C9C9C` |

Лицензия [MIT](LICENSE).
