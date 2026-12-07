class org.aswing.event.ListDataEvent extends org.aswing.Event
{
   var index0;
   var index1;
   var removedItems;
   static var CONTENTS_CHANGED = "CONTENTS_CHANGED";
   static var INTERVAL_ADDED = "INTERVAL_ADDED";
   static var INTERVAL_REMOVED = "INTERVAL_REMOVED";
   function ListDataEvent(source, type, index0, index1, removedItems)
   {
      super(source,type);
      this.index0 = index0;
      this.index1 = index1;
      this.removedItems = removedItems.concat();
   }
   function getType()
   {
      return super.getType();
   }
   function getIndex0()
   {
      return this.index0;
   }
   function getIndex1()
   {
      return this.index1;
   }
   function getRemovedItems()
   {
      return this.removedItems.concat();
   }
   function toString()
   {
      return "ListDataEvent[type=" + this.getType() + ",index0=" + this.index0 + ",index1=" + this.index1 + "]";
   }
}
