class org.aswing.dnd.ListSourceData extends org.aswing.dnd.SourceData
{
   var itemIndices;
   static var DEFAULT_LIST_AUTO_DRAG_DATA_NAME = "DEFAULT_LIST_AUTO_DRAG_DATA_NAME";
   function ListSourceData(name, itemIndices)
   {
      super(name,itemIndices);
      this.itemIndices = itemIndices;
   }
   function getItemIndices()
   {
      return this.itemIndices;
   }
}
