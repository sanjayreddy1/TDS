enum Priority {
  low(0),
  medium(1),
  high(2),
  critical(3);

  final int rank;
  const Priority(this.rank);

  String get value => name;

  static Priority fromString(String s) {
    return Priority.values.firstWhere(
      (e) => e.value == s,
      orElse: () => Priority.medium,
    );
  }
}
