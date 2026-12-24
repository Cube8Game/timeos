# Principles of TimeOS
There are a few design principles that all TimeOS programs are expected to follow.
## Everything is an object.
All data that is stored or shared between programs should be a TimeOS object. This means that data may not just be represented as its binary form when it is stored on the disk or when it is being sent to another program. This is both a recommendation, and a technical restriction, as both the filesystem and IPC make use TimeOS objects for data representation.
## The OS does almost everything.
Programs shouldn't have their own implementations of basic functionality. If the OS has an abstraction, use it. If not, contribute it or raise an issue.
## Everything is reusable.
Assets should be stored as standard TimeOS objects and avoid using custom formats as much as possible. Other programs should be able to read and make use of your program's assets, even if you only intend to use an asset for that program.
