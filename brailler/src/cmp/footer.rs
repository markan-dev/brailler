use yew::prelude::*;

#[component]
pub fn Footer() -> Html {
    html! {
        <footer
            class="w-full bg-gray-200 dark:bg-gray-950 text-gray-700 dark:text-gray-300"
        >
            <div
                class="max-w-3xl mx-auto px-4 py-10 flex flex-col sm:flex-row items-center justify-center gap-1 text-sm text-center"
            >
                <span>
                    { "Author: " }
                    <strong class="whitespace-nowrap">
                        { "Marek Kandulski" }
                    </strong>
                </span>
                <span class="p-2 text-gray-400 text-lg">{ "·" }</span>
                <a
                    href="https://matrix.to/#/@supersas:matrix.org"
                    class="p-2 rounded hover:underline"
                >
                    { "Matrix" }
                </a>
                <span class="text-gray-400 text-lg">{ "·" }</span>
                <a
                    href="https://codeberg.org/markan"
                    class="p-2 rounded hover:underline"
                >
                    { "Codeberg" }
                </a>
            </div>
        </footer>
    }
}
