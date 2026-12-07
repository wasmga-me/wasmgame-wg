class org.aswing.AbstractListCell implements org.aswing.ListCell
{
   var value;
   function AbstractListCell()
   {
   }
   function setListCellStatus(list, isSelected, index)
   {
      var _loc2_ = this.getCellComponent();
      if(isSelected)
      {
         _loc2_.setBackground(list.getSelectionBackground());
         _loc2_.setForeground(list.getSelectionForeground());
      }
      else
      {
         _loc2_.setBackground(list.getBackground());
         _loc2_.setForeground(list.getForeground());
      }
      _loc2_.setFont(list.getFont());
   }
   function setCellValue(value)
   {
      this.value = value;
   }
   function getCellValue()
   {
      return this.value;
   }
   function getCellComponent()
   {
      trace("Subclass should override this method");
      throw new Error("Subclass should override this method");
   }
}
