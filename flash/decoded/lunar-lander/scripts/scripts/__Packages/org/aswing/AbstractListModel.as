class org.aswing.AbstractListModel
{
   var listeners;
   function AbstractListModel()
   {
      this.listeners = new Array();
   }
   function addListDataListener(l)
   {
      this.listeners.push(l);
   }
   function removeListDataListener(l)
   {
      org.aswing.util.ArrayUtils.removeFromArray(this.listeners,l);
   }
   function fireContentsChanged(target, index0, index1, removedItems)
   {
      var _loc4_ = new org.aswing.event.ListDataEvent(target,org.aswing.event.ListDataEvent.CONTENTS_CHANGED,index0,index1,removedItems);
      var _loc2_ = this.listeners.length - 1;
      var _loc3_;
      while(_loc2_ >= 0)
      {
         _loc3_ = org.aswing.event.ListDataListener(this.listeners[_loc2_]);
         _loc3_.contentsChanged(_loc4_);
         _loc2_ = _loc2_ - 1;
      }
   }
   function fireIntervalAdded(target, index0, index1)
   {
      var _loc4_ = new org.aswing.event.ListDataEvent(target,org.aswing.event.ListDataEvent.INTERVAL_ADDED,index0,index1,[]);
      var _loc2_ = this.listeners.length - 1;
      var _loc3_;
      while(_loc2_ >= 0)
      {
         _loc3_ = org.aswing.event.ListDataListener(this.listeners[_loc2_]);
         _loc3_.intervalAdded(_loc4_);
         _loc2_ = _loc2_ - 1;
      }
   }
   function fireIntervalRemoved(target, index0, index1, removedItems)
   {
      var _loc4_ = new org.aswing.event.ListDataEvent(target,org.aswing.event.ListDataEvent.INTERVAL_REMOVED,index0,index1,removedItems);
      var _loc2_ = this.listeners.length - 1;
      var _loc3_;
      while(_loc2_ >= 0)
      {
         _loc3_ = org.aswing.event.ListDataListener(this.listeners[_loc2_]);
         _loc3_.intervalRemoved(_loc4_);
         _loc2_ = _loc2_ - 1;
      }
   }
}
