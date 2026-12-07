class org.aswing.ButtonGroup
{
   var buttons;
   var selection = null;
   function ButtonGroup()
   {
      this.buttons = new Array();
   }
   function append(b)
   {
      if(b == null)
      {
         return undefined;
      }
      this.buttons.push(b);
      if(b.isSelected())
      {
         if(this.selection == null)
         {
            this.selection = b.getModel();
         }
         else
         {
            b.setSelected(false);
         }
      }
      b.getModel().setGroup(this);
   }
   function remove(b)
   {
      if(b == null)
      {
         return undefined;
      }
      org.aswing.util.ArrayUtils.removeFromArray(this.buttons,b);
      if(b.getModel() == this.selection)
      {
         this.selection = null;
      }
      b.getModel().setGroup(null);
   }
   function contains(b)
   {
      var _loc2_ = 0;
      while(_loc2_ < this.buttons.length)
      {
         if(this.buttons[_loc2_] == b)
         {
            return true;
         }
         _loc2_ = _loc2_ + 1;
      }
      return false;
   }
   function getElements()
   {
      return org.aswing.util.ArrayUtils.cloneArray(this.buttons);
   }
   function getSelection()
   {
      return this.selection;
   }
   function setSelected(m, b)
   {
      var _loc3_;
      if(m != null)
      {
         if(b && m != this.selection)
         {
            _loc3_ = this.selection;
            this.selection = m;
            if(_loc3_ != null)
            {
               _loc3_.setSelected(false);
            }
            m.setSelected(true);
         }
         else if(!b && m == this.selection && this.selection.isAllowUnselectAllInGroup())
         {
            this.selection = null;
         }
      }
   }
   function isSelected(m)
   {
      return m == this.selection;
   }
   function getButtonCount()
   {
      return this.buttons.length;
   }
}
