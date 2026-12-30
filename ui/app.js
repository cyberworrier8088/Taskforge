const invoke = window.__TAURI__.core.invoke;

// Store DOM Elements
const addButton = document.querySelector("#add-task");
const dialog = document.querySelector("#task-dialog");
const form = document.querySelector("#task-form");
const cancelButton = document.querySelector("#cancel-task");
const taskList = document.querySelector("#task-list");
const taskCount = document.querySelector("#task-count");
const heading = document.querySelector("#task-heading");
const navButtons = document.querySelectorAll(".nav-link");

let tasks = [];
let currentView = "all";// Add Task - Open Dialog


addButton.addEventListener("click", function () {
    dialog.showModal();
    document.querySelector("#task-title").focus();
});

cancelButton.addEventListener("click", function () {
    dialog.close();
});

form.addEventListener("submit", async function (event) {
    event.preventDefault();

    const formData = new FormData(form);

    try {
        await invoke("create_task", {
            title: formData.get("title"),
            dueDate: formData.get("dueDate") || null
        });

        form.reset();
        dialog.close();
        await loadTasks();
    } catch (error) {
        console.error("Could not save task:", error);
    }
});

navButtons.forEach(function (button) {
    button.addEventListener("click", function () {

        currentView = button.dataset.view;

        navButtons.forEach(function (item) {
            item.classList.toggle("active", item === button);
        });

        heading.textContent = button.textContent;
        renderTasks();
    });
});

async function loadTasks() {
    try {
        tasks = await invoke("list_tasks");
        renderTasks();
    } catch (error) {
        console.error("Could not load tasks:", error);
    }
}

function renderTasks() {

    const visibleTasks = tasks.filter(function (task) {
        if (currentView === "done") return task.completed;
        if (currentView === "today") {
            const now = new Date();
            const year = now.getFullYear();
            const month = String(now.getMonth() + 1).padStart(2, "0");
            const day = String(now.getDate()).padStart(2, "0");

            return task.due_date === `${year}-${month}-${day}`;
        }
        return true;
    });

    taskList.replaceChildren();

    if (visibleTasks.length === 0) {
        const emptyMessage = document.createElement("p");
        emptyMessage.className = "empty-state";
        emptyMessage.textContent = "No tasks here yet.";
        taskList.append(emptyMessage);
    }

    visibleTasks.forEach(function (task) {
        const row = document.createElement("label");
        const checkbox = document.createElement("input");
        const title = document.createElement("span");

        checkbox.type = "checkbox";
        checkbox.checked = task.completed;
        checkbox.addEventListener("change", function () {
            task.completed = checkbox.checked;
            renderTasks();
        });

        title.textContent = task.title;
        row.append(checkbox, title);

        if (task.due_date) {
            const dueDate = document.createElement("small");
            dueDate.textContent = "Due " + task.due_date;
            row.append(dueDate);
        }

        taskList.append(row);
    });

    taskCount.textContent = visibleTasks.length + (visibleTasks.length === 1 ? " task" : " tasks");
}

loadTasks();