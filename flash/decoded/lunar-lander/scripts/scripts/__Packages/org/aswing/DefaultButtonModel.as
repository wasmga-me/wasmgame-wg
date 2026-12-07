class org.aswing.DefaultButtonModel extends org.aswing.EventDispatcher implements org.aswing.ButtonModel
{
   var addEventListener;
   var allowUnselectAllInGroup;
   var createEventObj;
   var dispatchEvent;
   var enabled;
   var group;
   var pressed;
   var released;
   var rollOver;
   var selected;
   function DefaultButtonModel()
   {
      super();
      this.enabled = true;
      this.rollOver = false;
      this.pressed = false;
      this.released = false;
      this.selected = false;
      this.allowUnselectAllInGroup = true;
   }
   function isPressed()
   {
      return this.pressed;
   }
   function isReleased()
   {
      return this.released;
   }
   function isSelected()
   {
      return this.selected;
   }
   function isEnabled()
   {
      return this.enabled;
   }
   function isRollOver()
   {
      return this.rollOver;
   }
   function setReleased(b)
   {
      if(this.released == b || !this.isEnabled())
      {
         return undefined;
      }
      this.released = b;
      if(this.released)
      {
         this.pressed = false;
      }
      this.fireStateChanged();
   }
   function setEnabled(b)
   {
      if(this.enabled == b)
      {
         return undefined;
      }
      this.enabled = b;
      if(!b)
      {
         this.pressed = false;
      }
      this.fireStateChanged();
   }
   function setSelected(b)
   {
      if(this.selected == b)
      {
         return undefined;
      }
      this.selected = b;
      this.fireStateChanged();
      this.fireSelectionChanged();
   }
   function setPressed(b)
   {
      if(this.pressed == b || !this.isEnabled())
      {
         return undefined;
      }
      this.pressed = b;
      if(this.pressed)
      {
         this.released = false;
      }
      this.fireStateChanged();
   }
   function setRollOver(b)
   {
      if(this.rollOver == b || !this.isEnabled())
      {
         return undefined;
      }
      this.rollOver = b;
      this.fireStateChanged();
   }
   function setGroup(group)
   {
      this.group = group;
   }
   function getGroup()
   {
      return this.group;
   }
   function setAllowUnselectAllInGroup(allow)
   {
      this.allowUnselectAllInGroup = allow;
   }
   function isAllowUnselectAllInGroup()
   {
      return this.allowUnselectAllInGroup;
   }
   function addChangeListener(func, obj)
   {
      return this.addEventListener(org.aswing.AbstractButton.ON_STATE_CHANGED,func,obj);
   }
   function addSelectionListener(func, obj)
   {
      return this.addEventListener(org.aswing.AbstractButton.ON_SELECTION_CHANGED,func,obj);
   }
   function fireStateChanged()
   {
      this.dispatchEvent(this.createEventObj(org.aswing.AbstractButton.ON_STATE_CHANGED));
   }
   function fireSelectionChanged()
   {
      this.dispatchEvent(this.createEventObj(org.aswing.AbstractButton.ON_SELECTION_CHANGED));
   }
   function toString()
   {
      return "org.aswing.DefaultButtonModel[]";
   }
}
