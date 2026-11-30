from .model import Task

class Store:
    def __init__(self):
        self.tasks = []
        self.next_id = 1

    def add(self, title):
        task = Task(self.next_id, title)
        self.next_id += 1
        self.tasks.append(task)
        return task

    def list(self):
        return [task for task in self.tasks if not task.archived]

    def complete(self, task_id):
        for task in self.tasks:
            if task.id == task_id:
                task.done = True
                return task
        raise KeyError(task_id)

    def archive(self, task_id):
        for task in self.tasks:
            if task.id == task_id:
                task.archived = True
                return task
        raise KeyError(task_id)
