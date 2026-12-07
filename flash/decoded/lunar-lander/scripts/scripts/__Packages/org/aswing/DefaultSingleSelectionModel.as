class org.aswing.DefaultSingleSelectionModel extends org.aswing.EventDispatcher implements org.aswing.SingleSelectionModel
{
   var addEventListener;
   var createEventObj;
   var dispatchEvent;
   var index;
   function DefaultSingleSelectionModel()
   {
      super();
      this.index = -1;
   }
   function getSelectedIndex()
   {
      return this.index;
   }
   function setSelectedIndex(index)
   {
      if(this.index != index)
      {
         this.index = index;
         this.fireChangeEvent();
      }
   }
   function clearSelection()
   {
      this.setSelectedIndex(-1);
   }
   function isSelected()
   {
      return this.getSelectedIndex() != -1;
   }
   function addChangeListener(func, obj)
   {
      return this.addEventListener(org.aswing.Component.ON_STATE_CHANGED,func,obj);
   }
   function fireChangeEvent()
   {
      this.dispatchEvent(this.createEventObj(org.aswing.Component.ON_STATE_CHANGED));
   }
}
