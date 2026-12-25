# Objects
A TimeOS object is a string of bytes that has capabilities with methods. It is not quite the same as an object in many object-oriented programming languages.
## Representation
Objects in TimeOS are just strings of bytes. They have a header at the beginning which indicates its type, as well as its size if applicable.
## Capabilities
A capability is a group of functions (methods) that will perform certain high-level tasks. For example, a capability that represents objects with a readable text representation might have a method called `to_string()` which could return the object as a null-terminated string. An object can have any number of capabilities, and one function can be used as multiple methods. 

