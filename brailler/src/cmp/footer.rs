use yew::prelude::*;

#[component]
pub fn Footer() -> Html {
    html! {
        <footer
            class="w-full bg-gray-200 dark:bg-gray-950 text-gray-700 dark:text-gray-300 px-4 py-10 flex flex-col sm:flex-row items-center justify-center gap-3 text-sm"
        >
            <strong>{ "Marek Kandulski" }</strong>
            <span>{ "·" }</span>
            <a
                href="https://matrix.to/#/@supersas:matrix.org"
                class="hover:underline"
            >
                { "Matrix" }
            </a>
            <span>{ "·" }</span>
            <a href="https://codeberg.org/markan" class="hover:underline">
                { "Codeberg" }
            </a>
        </footer>
    }
}
